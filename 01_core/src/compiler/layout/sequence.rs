//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/layout/sequence.md
//! @prompt-hash 7710d166
//! @layer L1
//! @updated 2026-10-24
//!
//! Layout de `Content::Sequence` — iteração peekable com sticky
//! lookahead e spacing collapse. Extraído de `layout/mod.rs` no P425
//! (ADR-0109 forma B).

use crate::entities::elements::block::BlockElem;
use crate::entities::elements::block::BlockHeight;
use crate::entities::{content::Content, image_sizer::ImageSizer, layout_types::Pt};

use super::metrics::FontMetrics;
use super::{ItemGroup, Layouter};

mod fractional_preflight;
pub(super) mod inline_allocation;
mod inline_prefix;

#[cfg(test)]
use self::fractional_preflight::fractional_region_remaining;
use self::fractional_preflight::{
    fractional_block, fractional_preflight, fractional_share, settle, spacing_block,
    FractionalRegionBasis, Settled,
};
#[cfg(test)]
use self::inline_prefix::{
    p1380_inline_safe_styles, p1380_is_unwrapped, p1389_single_word,
};

/// Layout de uma sequência de conteúdos.
///
/// P250 — refactor Sequence consumer para peekable + neighbour context.
/// Permite:
/// - Sticky lookahead (Block.sticky=true detecta next; se combined_h >
///   remaining + cabe em página inteira → new_page() antes do block).
/// - Spacing collapse via Layouter fields `prev_block_below_pending` +
///   `block_chain_active`.
#[derive(Clone, Copy)]
enum PartRoutes<'a> {
    Source(&'a [super::page_running_requests::Cursor]),
    Mixed(&'a [Option<super::page_running_requests::Cursor>]),
}

pub(super) fn layout<M: FontMetrics, S: ImageSizer>(
    layouter: &mut Layouter<'_, M, S>,
    parts: &[Content],
) {
    layout_with_routes(layouter, parts, None);
}

pub(super) fn layout_mixed_source_parts<M: FontMetrics, S: ImageSizer>(
    layouter: &mut Layouter<'_, M, S>,
    parts: &[Content],
    routes: &[Option<super::page_running_requests::Cursor>],
) {
    if parts.len() != routes.len() {
        if let Some(pass) = &mut layouter.page_running_pass {
            pass.invalid = true;
        }
        layouter
            .layout_errors
            .push(crate::entities::source_result::SourceDiagnostic::error(
            layouter.current_source_span,
            crate::entities::source_result::Message::new(
                crate::entities::source_result::MessageKey::SourcePartRouteCountInvalid,
                vec![],
            ),
        ));
        return;
    }
    layout_with_routes(layouter, parts, Some(PartRoutes::Mixed(routes)));
}

fn layout_with_routes<M: FontMetrics, S: ImageSizer>(
    layouter: &mut Layouter<'_, M, S>,
    parts: &[Content],
    planned: Option<PartRoutes<'_>>,
) {
    layouter.observe_page_environment();
    super::paragraph_indent::start_scope(layouter, parts);
    let needs_bidi = layouter.bidi_cursor.is_some()
        || parts.split(|p| matches!(p, Content::Parbreak)).any(|p| {
            super::paragraph::shared_direction(p, &layouter.chain)
                .and_then(|d| super::bidi_origin::prepare(layouter, p, d))
                .is_some()
        });
    if !needs_bidi
        && !layouter.paragraph_planning_suppressed
        && super::paragraph_plan::try_parts(layouter, parts)
    {
        return;
    }
    let previous = layouter.paragraph_planning_suppressed;
    layouter.paragraph_planning_suppressed = true;
    layout_parts(layouter, parts, FractionalRegionBasis::Inherited, planned);
    layouter.paragraph_planning_suppressed = previous;
}

/// P1379 — entrada exclusiva para uma região irmã criada por `colbreak()`.
/// O próprio content é emprestado: Sequence usa a fatia existente, singleton
/// usa `from_ref` e vazio não aloca.
pub(super) fn layout_segmented_region<M: FontMetrics, S: ImageSizer>(
    layouter: &mut Layouter<'_, M, S>,
    content: &Content,
) {
    layout_segmented_region_planned(layouter, content, None);
}

pub(super) fn layout_segmented_region_planned<M: FontMetrics, S: ImageSizer>(
    layouter: &mut Layouter<'_, M, S>,
    content: &Content,
    planned: Option<&[super::page_running_requests::Cursor]>,
) {
    let content = content.source_body();
    if let Content::Styled(styled) = content {
        let body = &styled.body;
        let styles = &styled.styles;
        let previous_chain = layouter.chain.clone();
        let previous_style = layouter.style.clone();
        layouter.chain = layouter.chain.push_styles(styles);
        layouter.style = crate::entities::layout_types::TextStyle::from(&layouter.chain);
        layout_segmented_unstyled(layouter, body, planned);
        layouter.chain = previous_chain;
        layouter.style = previous_style;
        return;
    }
    layout_segmented_unstyled(layouter, content, planned);
}

fn layout_segmented_unstyled<M: FontMetrics, S: ImageSizer>(
    layouter: &mut Layouter<'_, M, S>,
    content: &Content,
    planned: Option<&[super::page_running_requests::Cursor]>,
) {
    match content.source_body() {
        Content::Sequence(parts) => layout_parts(
            layouter,
            parts,
            FractionalRegionBasis::CursorRemaining,
            planned.map(PartRoutes::Source),
        ),
        Content::Empty => layout_parts(
            layouter,
            &[],
            FractionalRegionBasis::CursorRemaining,
            planned.map(PartRoutes::Source),
        ),
        other => layout_parts(
            layouter,
            std::slice::from_ref(other),
            FractionalRegionBasis::CursorRemaining,
            planned.map(PartRoutes::Source),
        ),
    }
}

/// One complete real paragraph, certified under the current original source cursor.
fn try_source_segment<M: FontMetrics, S: ImageSizer>(
    l: &mut Layouter<'_, M, S>,
    parts: &[Content],
    start: usize,
    planned: Option<PartRoutes<'_>>,
) -> Option<(usize, Option<super::paragraph_paint::CloseTail>)> {
    if start == 0
        || !matches!(parts[start - 1].source_body(), Content::Parbreak)
        || l.bidi_cursor.is_some()
        || l.active_paragraph_dir == Some(crate::entities::dir::Dir::RTL)
        || l.capture_html_context_markers
        || l.flow_suffix_transaction_active
        || !l.pending_footnote_bodies.is_empty()
        || !l.pending_footnote_frames.is_empty()
        || !l.pending_footnote_plans.is_empty()
        || l.footnote_capture.is_some()
        || l.fractional_block_height.is_some()
        || l.pending_bib_escape.is_some()
        || l.style.superscript
        || l.style.subscript
        || !l.link_capture.active.is_empty()
    {
        return None;
    }
    let end = start
        + parts[start..]
            .iter()
            .position(|p| matches!(p.source_body(), Content::Parbreak))?;
    if end == start
        || end - start > 2048
        || !super::paragraph_session::preserves_atom_boundaries(&parts[start..end])
    {
        return None;
    }
    for index in start..end {
        let route = match planned {
            Some(PartRoutes::Source(routes)) => Some(routes.get(index)?),
            Some(PartRoutes::Mixed(routes)) => Some(routes.get(index)?.as_ref()?),
            None => None,
        };
        if !l.certifies_pure_source_part(index, parts.len(), route) {
            return None;
        }
    }
    let saved_indent = l.paragraph_indent.clone();
    let mut tail = None;
    if !super::paragraph_plan::try_source_parts(l, &parts[start..end], &mut tail) {
        l.paragraph_indent = saved_indent;
        return None;
    }
    // Every admitted paragraph contains material Text; retain the ordinary
    // sibling state after that pure paragraph, leaving its Parbreak to dispatch.
    l.last_seen_item_group = None;
    l.parbreak_since_last_item = false;
    l.last_was_loose_item = false;
    l.enum_counter = None;
    if super::html_frame::items_have_material(&l.regions.current.current_line) {
        l.block_chain_active = false;
        l.prev_block_below_pending = 0.0;
    }
    Some((end, tail))
}

fn layout_parts<M: FontMetrics, S: ImageSizer>(
    layouter: &mut Layouter<'_, M, S>,
    parts: &[Content],
    basis: FractionalRegionBasis,
    planned: Option<PartRoutes<'_>>,
) {
    // The immutable tree follows original children through their existing
    // typed source routes. A refused enclosing scope cannot certify a partial
    // transparent descendant without its exterior siblings.
    let inherited_inline_allocation = layouter.inline_allocation.take();
    let owns_inline_scope = inherited_inline_allocation.is_none();
    let mut inline_allocation = inherited_inline_allocation
        .clone()
        .unwrap_or_else(|| inline_allocation::prepare(layouter, parts));
    let mut inline_allocation_base = 0usize;
    let saved_text_segment = layouter.text_segment_chain.clone();
    let saved_geometric_lines = layouter.geometric_text_lines;
    if !super::html_frame::items_have_causal_line(&layouter.regions.current.current_line)
    {
        layouter.text_segment_chain = Some(layouter.chain.clone());
    }
    let enclosing_dir = layouter.active_paragraph_dir;
    let enclosing_scope = layouter.bidi_scope_active;
    layouter.bidi_scope_active = true;
    let saved_below = layouter.prev_block_below_pending;
    let saved_chain = layouter.block_chain_active;
    let saved_descent = layouter.prev_block_equation_descent;
    let saved_fractional_height = layouter.fractional_block_height;
    let settled = settle(
        parts,
        layouter.regions.current.current_items.is_empty()
            && !super::html_frame::items_have_material(
                &layouter.regions.current.current_line,
            ),
        |block| super::block::effective(layouter, block),
    );
    let distribution = fractional_preflight(layouter, parts, basis, settled.as_deref());
    let settled_at = |index: usize| settled.as_ref().and_then(|s| s.get(index).copied());
    let share = |weight: f64| {
        distribution
            .and_then(|(remaining, total, _)| fractional_share(remaining, weight, total))
    };
    if let Some(prefix) =
        distribution.and_then(|(_, _, prefix)| prefix).filter(|p| p.multiline)
    {
        layouter.geometric_text_lines = true;
        layouter.text_segment_chain =
            super::paragraph::shared_chain(&parts[..prefix.block_index], &layouter.chain);
    }
    let terminal_flow_index = parts.iter().enumerate().rposition(|(index, part)| {
        !matches!(part, Content::Space | Content::SpaceFromNewline | Content::Empty)
            && (settled.is_none() || !matches!(part, Content::Parbreak))
            && settled_at(index) != Some(Settled::Skip)
    });
    let terminal_run_start =
        terminal_flow_index.filter(|_| settled.is_some()).map(|terminal| {
            let boundary =
                parts[..terminal].iter().enumerate().rposition(|(index, part)| {
                    settled_at(index) != Some(Settled::Skip)
                        && matches!(
                            part.source_body(),
                            Content::Block(_)
                                | Content::VSpace(_)
                                | Content::Parbreak
                                | Content::Pagebreak(_)
                                | Content::Colbreak(_)
                        )
                });
            let from = boundary.map_or(0, |index| index + 1);
            parts[from..=terminal]
                .iter()
                .position(|part| {
                    !matches!(
                        part,
                        Content::Space | Content::SpaceFromNewline | Content::Empty
                    )
                })
                .map_or(terminal, |offset| from + offset)
        });

    let mut iter = parts.iter().peekable();
    let mut part_index = 0usize;
    let mut text_segment_start = 0usize;
    let mut owns_text_segment = !super::html_frame::items_have_causal_line(
        &layouter.regions.current.current_line,
    );
    let mut previous_tail = None;
    while let Some(part) = iter.next() {
        if settled_at(part_index) == Some(Settled::Skip) {
            part_index += 1;
            continue;
        }
        let tail = previous_tail.take();
        if part_index > 0
            && matches!(parts[part_index - 1].source_body(), Content::Parbreak)
        {
            let end = parts[part_index..]
                .iter()
                .position(|p| {
                    matches!(p.source_body(), Content::Parbreak | Content::SetPage(_))
                })
                .map_or(parts.len(), |n| part_index + n);
            super::footnote::preflight_following_prose(layouter, &parts[part_index..end]);
        }
        if enclosing_dir.is_none()
            && (part_index == 0
                || matches!(
                    parts[part_index - 1].source_body(),
                    Content::Parbreak | Content::SetPage(_)
                ))
        {
            let end = parts[part_index..]
                .iter()
                .position(|p| {
                    matches!(p.source_body(), Content::Parbreak | Content::SetPage(_))
                })
                .map_or(parts.len(), |n| part_index + n);
            layouter.active_paragraph_dir = super::paragraph::shared_direction(
                &parts[part_index..end],
                &layouter.chain,
            );
            if !enclosing_scope {
                layouter.bidi_cursor = layouter.active_paragraph_dir.and_then(|d| {
                    super::bidi_origin::prepare(layouter, &parts[part_index..end], d)
                });
            }
        }
        super::footnote::preflight_carrier(layouter, &parts[part_index..]);
        if distribution.is_none() {
            if let Some((end, tail)) =
                try_source_segment(layouter, parts, part_index, planned)
            {
                previous_tail = tail;
                for _ in part_index + 1..end {
                    let _ = iter.next();
                }
                part_index = end;
                continue;
            }
        }

        // **P864** — detetar `Content::Parbreak` entre itens do mesmo grupo.
        // Se o item anterior (mesmo tipo) foi separado por um Parbreak,
        // aplica o espaçamento de parágrafo entre grupos e reinicia o estado
        // de agrupamento de *espaçamento* (`last_was_loose_item`).
        //
        // **P1016** — o `enum_counter` NÃO é reiniciado aqui. Medido no
        // vanilla: `+ a\n+ b\n\n+ c` numera `1. 2. 3.` — a numeração
        // atravessa a linha em branco. Só conteúdo real termina a lista.
        if let Some(group) = item_group(part) {
            let changed_list_kind = matches!(
                (layouter.last_seen_item_group, group),
                (Some(ItemGroup::List), ItemGroup::Enum)
                    | (Some(ItemGroup::Enum), ItemGroup::List)
            );
            if changed_list_kind {
                let size = layouter.style.size.0;
                let spacing = super::paragraph::spacing_for_size(&layouter.chain, size);
                let leading =
                    match layouter.chain.custom("par.leading") {
                        Some(crate::entities::value::Value::Length(length)) => {
                            length.resolve_pt(size)
                        }
                        _ => layouter.style.leading.map_or(
                            size * super::vanilla_defaults::PAR_LEADING,
                            |length| length.resolve_pt(size),
                        ),
                    };
                layouter.regions.current.cursor_y += Pt(spacing - leading);
                layouter.last_was_loose_item = false;
            } else if layouter.parbreak_since_last_item
                && layouter.last_seen_item_group == Some(group)
            {
                layouter.regions.current.cursor_y += paragraph_advance(layouter);
                layouter.last_was_loose_item = false;
            }
            layouter.last_seen_item_group = Some(group);
            layouter.parbreak_since_last_item = false;
        } else if matches!(part, Content::Parbreak) {
            // Marca que um Parbreak ocorreu desde o último item, desde que
            // ainda estejamos num contexto de agrupamento válido.
            if layouter.last_seen_item_group.is_some() {
                layouter.parbreak_since_last_item = true;
            }
        } else if !matches!(
            part,
            Content::Space
                | Content::SpaceFromNewline
                | Content::Empty
                | Content::Styled(..)
        ) {
            // Qualquer outro conteúdo real quebra a consecutividade.
            layouter.last_seen_item_group = None;
            layouter.parbreak_since_last_item = false;
        }

        // P250 — sticky pre-layout lookahead 1-block.
        if matches!(part, Content::Block(e)
            if super::block::effective(layouter, e).map_or(e.sticky, |e| e.sticky))
        {
            if let Some(next) = iter.peek() {
                let avail_w = layouter.available_width();
                let (_, part_h) = layouter.measure_content_constrained(part, avail_w);
                let (_, next_h) = layouter.measure_content_constrained(next, avail_w);
                let combined = part_h + next_h;
                let remaining =
                    layouter.page_bottom_limit() - layouter.regions.current.cursor_y.0;
                let page_usable = layouter.available_height();
                if combined > remaining && combined <= page_usable {
                    layouter.new_page();
                }
                // else: cabem ambos OU overlong → emit normal.
            }
        }

        let inline_prefix = distribution.and_then(|(_, _, inline_prefix)| inline_prefix);
        if part_index == 0
            && inline_prefix.is_some_and(|prefix| prefix.first_fragment_overlong)
        {
            // P1391 — a palavra overlong fecha-se dentro do próprio layout de
            // texto, antes de Sequence alcançar `wrap_before`. Armar o próximo
            // flush preserva o ascent/leading exterior nesse fechamento único.
            layouter.arm_wrapped_inline_prefix_line();
        }
        if inline_prefix.is_some_and(|prefix| prefix.wrap_before == Some(part_index))
            && super::html_frame::items_have_material(
                &layouter.regions.current.current_line,
            )
        {
            layouter.flush_wrapped_inline_prefix_line();
        }
        if let Some(adjustment) = inline_prefix
            .filter(|prefix| prefix.wrap_before == Some(part_index))
            .map(|prefix| prefix.second_smaller_baseline_adjustment)
            .filter(|adjustment| *adjustment > 0.0)
        {
            layouter.regions.current.cursor_y += Pt(-adjustment);
        }
        if inline_prefix.is_some_and(|prefix| {
            prefix.wrap_before.is_some_and(|index| part_index > index)
                && part_index < prefix.block_index
                && matches!(
                    part,
                    Content::Space | Content::SpaceFromNewline | Content::Empty
                )
        }) && super::html_frame::items_have_material(
            &layouter.regions.current.current_line,
        ) {
            layouter.flush_wrapped_inline_prefix_line();
        }
        let geometric_prefix = inline_prefix
            .is_some_and(|prefix| prefix.geometric && prefix.block_index == part_index);
        let ordinary_boundary = matches!(
            part.source_body(),
            Content::Block(_) | Content::Align(_) | Content::Parbreak
        ) && inline_prefix
            .is_none_or(|prefix| prefix.block_index != part_index);
        if geometric_prefix || ordinary_boundary {
            if owns_text_segment {
                super::paragraph::close_segment(
                    layouter,
                    &parts[text_segment_start..part_index],
                    tail,
                );
            } else if let Some(chain) = layouter.text_segment_chain.clone() {
                super::paragraph::close_in_chain_with_tail(layouter, chain, true, tail);
            }
            if inline_prefix.is_some_and(|p| p.multiline && p.block_index == part_index) {
                layouter.geometric_text_lines = saved_geometric_lines;
            }
        }
        if inline_prefix
            .is_some_and(|prefix| !prefix.geometric && prefix.block_index == part_index)
        {
            // P1388 — o whitespace terminal pode já ter fechado a linha.
            // A boundary pertence ao prefixo confirmado, não ao estado
            // incidental de `current_line`, e deve ser aplicada uma vez.
            if super::html_frame::items_have_material(
                &layouter.regions.current.current_line,
            ) {
                if inline_prefix.is_some_and(|prefix| prefix.wrap_before.is_some()) {
                    layouter.flush_wrapped_inline_prefix_line();
                } else {
                    layouter.flush_line();
                }
            }
            layouter.regions.current.cursor_y +=
                Pt(inline_prefix.map(|prefix| prefix.block_boundary).unwrap_or(0.0));
        }

        layouter.fractional_block_height = match (distribution, fractional_block(part)) {
            (Some(_), Some(_))
                if matches!(settled_at(part_index), Some(Settled::Spacing(_))) =>
            {
                match settled_at(part_index) {
                    Some(Settled::Spacing(weight)) => share(weight),
                    Some(Settled::Keep | Settled::Skip | Settled::Block { .. })
                    | None => None,
                }
            }
            (Some((remaining, total, _)), Some(block)) => match block.height {
                Some(BlockHeight::Fractional(weight)) => {
                    fractional_share(remaining, weight, total)
                }
                _ => None,
            },
            (None, _) => saved_fractional_height,
            _ => None,
        };
        if distribution.is_some()
            && Some(part_index)
                == if settled.is_some() {
                    terminal_run_start
                } else {
                    terminal_flow_index
                }
        {
            layouter.fractional_flow_tail_pending = true;
        }
        if distribution.is_some() && part_index > 0 {
            if let Some(previous) = fractional_block(&parts[part_index - 1]) {
                if let Some(chain) =
                    super::paragraph::shared_chain(&parts[part_index..], &layouter.chain)
                {
                    layouter.fractional_flow_tail_pending = true;
                    if previous.below.is_none() && previous.spacing.is_none() {
                        layouter.prev_block_below_pending = layouter
                            .prev_block_below_pending
                            .max(super::paragraph::spacing(&chain));
                    }
                }
            }
        }
        let planning_guard = layouter.paragraph_planning_suppressed;
        let before_flow_break = parts[part_index + 1..]
            .iter()
            .enumerate()
            .find(|(offset, part)| {
                !matches!(
                    part,
                    Content::Empty | Content::Space | Content::SpaceFromNewline
                ) && settled_at(part_index + 1 + offset) != Some(Settled::Skip)
            })
            .is_none_or(|(_, part)| {
                matches!(part, Content::Pagebreak(_) | Content::Parbreak)
            })
            && settled.is_some()
            || parts[part_index + 1..]
                .iter()
                .find(|part| {
                    !matches!(
                        part,
                        Content::Empty | Content::Space | Content::SpaceFromNewline
                    )
                })
                .is_some_and(|part| {
                    matches!(part, Content::Pagebreak(_) | Content::Parbreak)
                });
        if (terminal_flow_index == Some(part_index) || before_flow_break)
            && !super::html_frame::items_have_material(
                &layouter.regions.current.current_line,
            )
        {
            layouter.paragraph_planning_suppressed = false;
        }
        // An item's body owns its own sibling scope. Nested sequences may
        // clear their grouping, but cannot erase this exterior item boundary.
        let item_group_state = match item_group(part) {
            Some(ItemGroup::List | ItemGroup::Enum) => Some((
                layouter.last_seen_item_group.take(),
                std::mem::take(&mut layouter.parbreak_since_last_item),
            )),
            Some(ItemGroup::Terms) | None => None,
        };
        let child_allocation = match inline_allocation.as_ref() {
            inline_allocation::Node::Sequence(children) => children
                .get(part_index - inline_allocation_base)
                .cloned()
                .unwrap_or_else(|| {
                    Some(std::sync::Arc::new(inline_allocation::Node::Blocked))
                }),
            inline_allocation::Node::Blocked
            | inline_allocation::Node::Fraction { .. } => {
                (!inline_allocation::independent(part))
                    .then(|| std::sync::Arc::new(inline_allocation::Node::Blocked))
            }
        };
        let saved_child_allocation =
            std::mem::replace(&mut layouter.inline_allocation, child_allocation);
        let (fraction_above, fraction_below) = match settled_at(part_index) {
            Some(Settled::Block { above, below }) => (above, below),
            Some(Settled::Keep | Settled::Skip | Settled::Spacing(_)) | None => {
                (None, None)
            }
        };
        if let Some(weight) = fraction_above {
            let own =
                std::mem::replace(&mut layouter.fractional_block_height, share(weight));
            layouter
                .layout_content(&spacing_block(Some(BlockHeight::Fractional(weight))));
            layouter.fractional_block_height = own;
        }
        if let Some(routes) = planned {
            let route = match routes {
                PartRoutes::Source(routes) => routes.get(part_index).map(Some),
                PartRoutes::Mixed(routes) => routes.get(part_index).map(Option::as_ref),
            };
            match route {
                Some(Some(cursor)) => {
                    layouter.layout_planned_cursor(cursor.clone(), part, false)
                }
                Some(None) => layouter.layout_content(part),
                None => {
                    if let Some(pass) = &mut layouter.page_running_pass {
                        pass.invalid = true;
                    }
                    layouter.layout_errors.push(
                        crate::entities::source_result::SourceDiagnostic::error(layouter.current_source_span, crate::entities::source_result::Message::new(crate::entities::source_result::MessageKey::SourcePartRouteInvalid, vec![])),
                    );
                    layouter.layout_content(part);
                }
            }
        } else {
            layouter.layout_planned_child(
                crate::compiler::introspect::page_running::PlanEdge::SequencePart(
                    part_index,
                ),
                part,
            );
        }
        if distribution.is_some()
            && settled.is_some()
            && Some(part_index) == terminal_flow_index
            && parts[part_index + 1..]
                .iter()
                .any(|part| matches!(part.source_body(), Content::Parbreak))
        {
            layouter.fractional_flow_tail_pending = false;
        }
        if let Some(weight) = fraction_below {
            let own =
                std::mem::replace(&mut layouter.fractional_block_height, share(weight));
            layouter
                .layout_content(&spacing_block(Some(BlockHeight::Fractional(weight))));
            layouter.fractional_block_height = own;
        }
        if let Some((group, parbreak)) = item_group_state {
            layouter.last_seen_item_group = group;
            layouter.parbreak_since_last_item = parbreak;
        }
        layouter.inline_allocation = saved_child_allocation;
        if owns_inline_scope && matches!(part.source_body(), Content::SetPage(_)) {
            // Restart the complete original suffix only after the real typed
            // page dispatch installed its geometry. Original source indices
            // above remain unchanged; only assignment lookup uses this base.
            inline_allocation_base = part_index + 1;
            inline_allocation =
                inline_allocation::prepare(layouter, &parts[inline_allocation_base..]);
        }
        layouter.paragraph_planning_suppressed = planning_guard;
        layouter.fractional_block_height = saved_fractional_height;

        // **P1107** — preservação da cadeia de colapso de margens:
        // Apenas elementos de bloco (Block, Shape, Parbreak, Heading, Equation)
        // e nós transparentes (Space, Empty quando fora de linha aberta)
        // mantêm o estado de colapso de margens.
        // **P1107/P1108** — Preservação da cadeia de colapso de margens:
        // A cadeia só é interrompida quando uma linha de texto inline aberta é populada.
        if super::html_frame::items_have_material(&layouter.regions.current.current_line)
        {
            layouter.block_chain_active = false;
            layouter.prev_block_below_pending = 0.0;
        }

        // P505 — apenas ListItem/EnumItem consecutivos com tight=false
        // partilham o espaçamento de parágrafo; qualquer outro conteúdo
        // reseta o estado.
        if !matches!(part, Content::ListItem(_) | Content::EnumItem(_)) {
            layouter.last_was_loose_item = false;
        }
        if !matches!(
            part,
            Content::EnumItem(_)
                | Content::SpaceFromNewline
                | Content::Space
                | Content::Parbreak
                | Content::Empty
                | Content::Styled(..)
        ) {
            layouter.enum_counter = None;
        }
        if super::paragraph::shared_chain(std::slice::from_ref(part), &layouter.chain)
            .is_none()
        {
            text_segment_start = part_index + 1;
            layouter.text_segment_chain = Some(layouter.chain.clone());
            owns_text_segment = !super::html_frame::items_have_causal_line(
                &layouter.regions.current.current_line,
            );
        }
        part_index += 1;
    }

    layouter.text_segment_chain = saved_text_segment;
    layouter.geometric_text_lines = saved_geometric_lines;

    // Preservar estado da cadeia anterior se a sequência foi composta exclusivamente por nós transparentes/estilos
    let is_transparent = parts.iter().all(|p| {
        matches!(
            p,
            Content::Empty
                | Content::Styled(..)
                | Content::Space
                | Content::SpaceFromNewline
                | Content::Parbreak
        )
    });
    if is_transparent && saved_chain {
        layouter.prev_block_below_pending = saved_below;
        layouter.block_chain_active = saved_chain;
        layouter.prev_block_equation_descent = saved_descent;
    }
    if distribution.is_some()
        && super::html_frame::items_have_material(&layouter.regions.current.current_line)
    {
        layouter.fractional_flow_tail_pending = true;
    }
    layouter.fractional_block_height = saved_fractional_height;
    if super::html_frame::items_have_material(&layouter.regions.current.current_line) {
        if let Some(dir) = layouter.active_paragraph_dir {
            layouter.pending_line_dir = Some(dir);
        }
    }
    layouter.active_paragraph_dir = enclosing_dir;
    if !enclosing_scope {
        layouter.bidi_cursor = None;
    }
    layouter.inline_allocation = inherited_inline_allocation;
    layouter.bidi_scope_active = enclosing_scope;
}

/// **P864** — devolve o grupo de item estrutural reconhecido, se aplicável.
fn item_group(content: &Content) -> Option<ItemGroup> {
    match content.source_body() {
        Content::ListItem(_) => Some(ItemGroup::List),
        Content::EnumItem(_) => Some(ItemGroup::Enum),
        Content::TermItem(_) => Some(ItemGroup::Terms),
        _ => None, // neutro: N16[β] — Content atómico sem sub-sequência retorna None (projeção de container)
    }
}

/// **P864** — avanço vertical de parágrafo (top-edge + |bottom-edge| +
/// leading default), usado como espaçamento entre grupos separados por
/// `Content::Parbreak`.
fn paragraph_advance<M: FontMetrics, S: ImageSizer>(layouter: &Layouter<M, S>) -> Pt {
    let font_size = layouter.style.size;
    let (top, bottom) = layouter.metrics.text_edges(font_size, &layouter.style);
    let leading = layouter
        .style
        .leading
        .map(|l| l.resolve_pt(font_size.val()))
        // PAR_LEADING, ver vanilla_defaults.rs
        .unwrap_or_else(|| font_size.val() * super::vanilla_defaults::PAR_LEADING);
    top + Pt(-bottom.0) + Pt(leading)
}

#[cfg(test)]
mod p1374_tests {
    use super::*;

    #[test]
    fn p1374_fractional_share_is_proportional_and_zero_safe() {
        assert_eq!(fractional_share(186.0, 1.0, 3.0), Some(62.0));
        assert_eq!(fractional_share(186.0, 2.0, 3.0), Some(124.0));
        assert_eq!(fractional_share(186.0, 0.0, 0.0), Some(0.0));
        assert_eq!(fractional_share(186.0, 1.0, 0.0), None);
    }
}

#[cfg(test)]
mod p1375_tests {
    use std::sync::Arc;

    use crate::entities::{
        content::Content,
        corners::Corners,
        elements::block::{BlockElem, BlockHeight},
        layout_types::Length,
        sides::Sides,
        style::Styles,
    };

    use super::fractional_block;

    fn fractional(weight: f64) -> Content {
        Content::Block(Arc::new(BlockElem {
            fractions: Default::default(),
            shape: None,
            omitted: 0,
            body: Content::text("body"),
            width: None,
            height: Some(BlockHeight::Fractional(weight)),
            inset: Sides::uniform(Length::ZERO),
            breakable: true,
            outset: Sides::uniform(Length::ZERO),
            radius: Corners::uniform(Length::ZERO),
            clip: false,
            fill: None,
            stroke: None,
            spacing: None,
            above: None,
            below: None,
            sticky: false,
        }))
    }

    #[test]
    fn p1375_styled_singleton_exposes_fractional_block() {
        for space in [Content::Space, Content::SpaceFromNewline] {
            let wrapped = Content::styled(
                Box::new(Content::sequence(vec![space, fractional(1.0)])),
                Styles::new(),
            );
            assert!(matches!(
                fractional_block(&wrapped).and_then(|block| block.height),
                Some(BlockHeight::Fractional(1.0))
            ));
        }
    }

    #[test]
    fn p1375_styled_ambiguous_sequence_fails_closed() {
        let wrapped = Content::styled(
            Box::new(Content::sequence(vec![fractional(1.0), fractional(2.0)])),
            Styles::new(),
        );
        assert!(fractional_block(&wrapped).is_none());
    }
}

#[cfg(test)]
mod p1376_tests {
    use super::fractional_region_remaining;

    #[test]
    fn p1376_continuous_column_uses_cursor_relative_region() {
        assert!(
            (fractional_region_remaining(220.0, 230.0, 10.0, true) - 220.0).abs() < 1e-9
        );
        assert!(
            (fractional_region_remaining(220.0, 230.0, 30.438, true) - 199.562).abs()
                < 1e-9
        );
        assert_eq!(fractional_region_remaining(220.0, 230.0, 30.438, false), 220.0);
    }
}

#[cfg(test)]
mod p1380_tests {
    use crate::entities::style::{Style, Styles};

    use super::{p1380_inline_safe_styles, p1380_is_unwrapped, p1389_single_word};

    #[test]
    fn p1380_wrap_permanece_opaco_e_p1381_delega_size_ao_prefixo() {
        assert!(p1380_is_unwrapped(85.0, 85.0));
        assert!(!p1380_is_unwrapped(85.001, 85.0));
        assert!(!p1380_is_unwrapped(f64::INFINITY, 85.0));

        assert!(p1380_inline_safe_styles(&Styles::from_iter([Style::strong()])));
        assert!(p1380_inline_safe_styles(&Styles::from_iter([Style::Size(
            crate::entities::layout_types::Length::pt(8.0)
        )])));
    }

    #[test]
    fn p1389_word_unico_rejeita_whitespace_interno() {
        assert!(p1389_single_word("More"));
        assert!(!p1389_single_word("More text"));
        assert!(!p1389_single_word("More\ntext"));
        assert!(!p1389_single_word(""));
    }
}

#[cfg(test)]
mod source_bidi_boundary_tests {
    use std::sync::Arc;

    use super::*;
    use crate::entities::{
        bidi_context::ParagraphBidiSegment,
        content::SetPageDelta,
        dir::Dir,
        file_id::FileId,
        image_sizer::NullImageSizer,
        introspector::{Introspector, TagIntrospector},
        layout_types::{FrameItem, Length, PageDimension, PageMarginSpec, TextStyle},
        span::Span,
        style::{Style, Styles},
        value::Value,
    };
    use comemo::Track;

    fn marker() -> Content {
        let span = Span::from_range(
            FileId::from_raw(std::num::NonZeroU16::new(1).unwrap()),
            3..24,
        );
        Content::SetPage(Arc::new(SetPageDelta {
            width: Some(PageDimension::Length(70.0)),
            height: Some(PageDimension::Length(400.0)),
            margin: Some(PageMarginSpec::uniform(0.0)),
            ..SetPageDelta::default()
        }))
        .with_source_span(span)
    }

    fn text(body: &str) -> Content {
        Content::styled(
            Content::text(body),
            Styles::new().push_custom("text.dir", Value::Dir(Dir::RTL)),
        )
    }

    fn layouter(
        intr: &dyn Introspector,
    ) -> Layouter<'_, super::super::FixedMetrics, NullImageSizer> {
        let mut l =
            Layouter::new(super::super::FixedMetrics, NullImageSizer, 12.0, intr.track());
        l.chain = l
            .chain
            .push_styles(&Styles::from_iter([Style::Size(Length::pt(12.0))]))
            .push_custom("par.justify", Value::Bool(false))
            .push_custom("text.hyphenate", Value::Bool(false));
        l.style = TextStyle::from(&l.chain);
        l
    }

    #[test]
    fn remaining_parity_root_source_page_boundaries_keep_complete_bidi_spans() {
        for prefix in [false, true] {
            let intr = TagIntrospector::empty();
            let mut l = layouter(&intr);
            let marker = marker();
            let span = marker.source_span();
            let mut parts = Vec::new();
            if prefix {
                parts.push(text("LEFT مرحبا"));
            }
            parts.push(marker.clone());
            parts.push(text("ABC 123 مرحبا"));
            l.layout_content(&Content::sequence(parts));
            assert_eq!(marker.source_span(), span);
            let doc = l.finish();
            assert_eq!(doc.pages.last().unwrap().width, 70.0);
            let mut words = 0;
            for page in &doc.pages {
                for item in &page.items {
                    if let FrameItem::Text { text, bidi, .. } = item {
                        let span =
                            bidi.as_ref().expect("source configuration is a boundary");
                        let ParagraphBidiSegment::Text { text: original, .. } =
                            &span.input().segments()[span.segment()]
                        else {
                            panic!("word must retain original text segment")
                        };
                        assert_eq!(span.input().base_dir(), Dir::RTL);
                        assert_eq!(original.get(span.range()), Some(text.as_str()));
                        words += 1;
                    }
                }
            }
            assert_eq!(words, if prefix { 5 } else { 3 });
        }
    }

    #[test]
    fn remaining_parity_root_source_page_boundary_preserves_opaque_sibling_refusal() {
        let intr = TagIntrospector::empty();
        let mut l = layouter(&intr);
        l.layout_content(&Content::sequence(vec![
            marker(),
            Content::metadata(Value::Int(7)),
            text("ABC 123 مرحبا"),
        ]));
        let doc = l.finish();
        let mut words = 0;
        for page in &doc.pages {
            for item in &page.items {
                if let FrameItem::Text { bidi, .. } = item {
                    words += 1;
                    assert!(
                        bidi.is_none(),
                        "configuration cannot erase an opaque sibling"
                    );
                }
            }
        }
        assert_eq!(words, 3, "refusal must retain the emitted words");
    }
}

#[cfg(test)]
mod r8_note_admission_tests {
    use super::*;
    use crate::entities::{
        elements::{
            footnote::FootnoteElem, linebreak::LinebreakElem, v_space::VSpaceElem,
        },
        image_sizer::NullImageSizer,
        introspector::{Introspector, TagIntrospector},
        layout_types::{FrameItem, Length, PageMargins},
    };
    use comemo::Track;
    #[test]
    fn r8_deferred_entry_moves_original_carrier_before_emission() {
        let intr = TagIntrospector::empty();
        let mut l = Layouter::new(
            super::super::FixedMetrics,
            NullImageSizer,
            11.0,
            (&intr as &dyn Introspector).track(),
        );
        l.page_config.width = 300.0;
        l.regions.current.width = 300.0;
        l.page_config.height = 100.0;
        l.regions.current.height = 100.0;
        l.page_config.margin = PageMargins::uniform(20.0);
        l.page_config.margin_spec =
            crate::entities::layout_types::PageMarginSpec::uniform(20.0);
        l.regions.current.cursor_x = Pt(20.0);
        l.regions.current.line_start_x = Pt(20.0);
        l.regions.current.cursor_y = Pt(20.0);
        l.initial_baseline_pending = true;
        l.line_assumed_ascent = None;
        let body = Content::sequence(vec![
            Content::text("LINE"),
            Content::Linebreak(std::sync::Arc::new(LinebreakElem {
                justify: false,
                justify_explicit: false,
            })),
            Content::text("TAIL"),
        ]);
        let parts = vec![
            Content::VSpace(std::sync::Arc::new(VSpaceElem {
                amount: Length::pt(45.0),
                weak: false,
                weak_explicit: false,
            })),
            Content::text("ALPHA"),
            Content::Footnote(std::sync::Arc::new(FootnoteElem {
                body,
                numbering: None,
                reference: None,
            })),
        ];
        layout(&mut l, &parts);
        let doc = l.finish();
        let page = doc.pages.iter().position(|p| super::super::tests::frame_items_recursive(&p.items).iter().any(|item| matches!(item, FrameItem::Text { text, .. } if text.as_str() == "ALPHA"))).unwrap();
        assert_eq!(page, 1, "carrier was not moved");
    }
}

#[cfg(test)]
mod template_paragraph_tests {
    use super::*;

    fn large(text: &str) -> Content {
        Content::styled(
            Content::text(text),
            crate::entities::style::Styles::from_iter([
                crate::entities::style::Style::Size(
                    crate::entities::layout_types::Length::pt(19.0),
                ),
            ]),
        )
    }
    fn render(
        body: Content,
        spacing: Option<crate::entities::layout_types::Length>,
    ) -> Vec<(String, f64, f64, f64)> {
        use crate::entities::{
            image_sizer::NullImageSizer,
            introspector::{Introspector, TagIntrospector},
            layout_types::{FrameItem, FrameVisitor},
        };
        use comemo::Track;
        let intr = TagIntrospector::empty();
        let mut l = super::super::Layouter::new(
            super::super::FixedMetrics,
            NullImageSizer,
            11.0,
            (&intr as &dyn Introspector).track(),
        );
        if let Some(spacing) = spacing {
            l.chain = l.chain.push_custom(
                "par.spacing",
                crate::entities::value::Value::Length(spacing),
            );
        }
        l.page_config.width = 320.0;
        l.page_config.height = 300.0;
        l.page_config.margin = crate::entities::layout_types::PageMargins::uniform(20.0);
        l.page_config.margin_spec =
            crate::entities::layout_types::PageMarginSpec::uniform(20.0);
        l.regions.current.width = 320.0;
        l.regions.current.height = 300.0;
        l.regions.current.cursor_x = crate::entities::layout_types::Pt(20.0);
        l.regions.current.line_start_x = crate::entities::layout_types::Pt(20.0);
        l.regions.current.cursor_y = crate::entities::layout_types::Pt(20.0);
        l.initial_baseline_pending = true;
        l.line_assumed_ascent = None;
        l.layout_content(&body);
        struct Words(Vec<(String, f64, f64, f64)>);
        impl FrameVisitor for Words {
            fn visit_text(&mut self, item: &FrameItem) {
                if let FrameItem::Text { text, pos, style, .. } = item {
                    if !text.trim().is_empty() {
                        self.0.push((text.to_string(), pos.x.0, pos.y.0, style.size.0));
                    }
                }
            }
        }
        let mut words = Words(Vec::new());
        for p in l.finish().pages {
            words.visit_items(&p.items);
        }
        words.0
    }

    fn author_y(words: &[(String, f64, f64, f64)]) -> f64 {
        words.iter().find(|w| w.0 == "AUTHOR").expect("author survives").2
    }
    #[test]
    fn template_paragraph_shared_size_owns_relative_spacing() {
        use crate::entities::layout_types::Length;
        for (spacing, delta) in
            [(None, 9.6), (Some(Length::em(2.0)), 16.0), (Some(Length::pt(25.0)), 0.0)]
        {
            let implicit = render(
                Content::sequence(vec![
                    large("TITLE"),
                    Content::Parbreak,
                    Content::text("AUTHOR"),
                ]),
                spacing,
            );
            let explicit = render(
                Content::sequence(vec![
                    Content::par(large("TITLE")),
                    Content::text("AUTHOR"),
                ]),
                spacing,
            );
            assert!(
                (author_y(&implicit) - author_y(&explicit) - delta).abs() < 0.001,
                "spacing={spacing:?}: {implicit:?} vs {explicit:?}"
            );
        }
    }
    #[test]
    fn template_paragraph_equal_siblings_do_not_create_shared_scope() {
        let siblings = render(
            Content::sequence(vec![
                large("TI"),
                large("TLE"),
                Content::Parbreak,
                Content::text("AUTHOR"),
            ]),
            None,
        );
        let explicit = render(
            Content::sequence(vec![
                Content::par(Content::sequence(vec![large("TI"), large("TLE")])),
                Content::text("AUTHOR"),
            ]),
            None,
        );
        assert!(
            (author_y(&siblings) - author_y(&explicit)).abs() < 0.001,
            "{siblings:?} vs {explicit:?}"
        );
    }
}

#[cfg(test)]
mod source_segment_tests {
    use super::*;
    use crate::compiler::layout::{
        page_running_requests::{PlannedPass, TraceSection},
        paragraph_session::{MetricIdentity, ParagraphSession},
        FixedMetrics,
    };
    use crate::compiler::{
        eval::EvalContext,
        introspect::page_running::{prepare_page_running_body, PlanPhase},
        realize::context_occurrences::ContextOccurrenceArena,
    };
    use crate::entities::{
        image_sizer::NullImageSizer,
        introspector::{Introspector, TagIntrospector},
        layout_types::{
            FrameItem, Length, PageMarginSpec, PageMargins, PagedDocument, TextStyle,
        },
        style_chain::StyleDelta,
        value::Value,
    };
    use comemo::Track;
    #[derive(Clone)]
    struct Provider {
        session: ParagraphSession,
        identity: MetricIdentity,
    }
    impl FontMetrics for Provider {
        fn paragraph_session(&self) -> Option<ParagraphSession> {
            Some(self.session.clone())
        }
        fn paragraph_identity(&self, _: &str, _: &TextStyle) -> Option<MetricIdentity> {
            Some(self.identity.clone())
        }
        fn advance(&self, t: &str, s: Pt, st: &TextStyle) -> Pt {
            FixedMetrics.advance(t, s, st)
        }
        fn vertical_metrics(&self, s: Pt, st: &TextStyle) -> (Pt, Pt) {
            FixedMetrics.vertical_metrics(s, st)
        }
        fn cap_height(&self, s: Pt, st: &TextStyle) -> Pt {
            FixedMetrics.cap_height(s, st)
        }
        fn text_edges(&self, s: Pt, st: &TextStyle) -> (Pt, Pt) {
            FixedMetrics.text_edges(s, st)
        }
    }
    fn provider() -> Provider {
        Provider {
            session: ParagraphSession::new(),
            identity: MetricIdentity::new(),
        }
    }
    fn input(word: &str) -> Content {
        Content::sequence(vec![
            Content::metadata(Value::Str("before".into())),
            Content::Parbreak,
            Content::text("Alpha"),
            Content::Space,
            Content::text(word),
            Content::Space,
            Content::text("epsilon"),
            Content::Parbreak,
            Content::metadata(Value::Str("after".into())),
        ])
    }
    fn run(
        p: &Provider,
        c: &Content,
        width: f64,
        size: f64,
    ) -> (PagedDocument, Vec<(String, PlanPhase, usize)>) {
        let mut arena = ContextOccurrenceArena::new(c);
        let mut frame = arena.frame();
        let mut ctx = EvalContext::new();
        let body = arena
            .evaluate(&mut frame, &mut ctx, |ctx| prepare_page_running_body(c, ctx))
            .unwrap();
        let intr = TagIntrospector::empty();
        let mut l = Layouter::new(
            p.clone(),
            NullImageSizer,
            size,
            (&intr as &dyn Introspector).track(),
        );
        l.chain = l.chain.push(StyleDelta {
            size: Some(Length::pt(size)),
            ..StyleDelta::empty()
        });
        l.style = TextStyle::from(&l.chain);
        l.page_config.width = width;
        l.page_config.height = 100.0;
        l.page_config.margin = PageMargins::uniform(10.0);
        l.page_config.margin_spec = PageMarginSpec::uniform(10.0);
        l.regions.current.width = width;
        l.regions.current.height = 100.0;
        l.regions.current.cursor_x = Pt(10.0);
        l.regions.current.line_start_x = Pt(10.0);
        l.regions.current.cursor_y = Pt(10.0);
        l.page_running_pass = Some(PlannedPass::new(&body, None));
        l.layout_planned_root(&body, TraceSection::Body);
        assert!(
            l.page_running_pass.as_ref().unwrap().coverage_complete(),
            "source facts lost"
        );
        assert!(l.layout_errors.is_empty());
        assert!(l.current_source_span.is_detached());
        let pass = l.page_running_pass.as_ref().unwrap();
        let facts = pass
            .trace
            .data
            .admissions
            .iter()
            .filter(|a| a.plan.required(a.packet, a.phase))
            .map(|a| {
                (
                    a.plan.node(a.packet).unwrap().content.elem_name().to_string(),
                    a.phase,
                    a.page.get(),
                )
            })
            .collect();
        (l.finish(), facts)
    }
    fn observe(d: &PagedDocument) -> Vec<(usize, String, u64, u64)> {
        d.pages
            .iter()
            .enumerate()
            .flat_map(|(i, p)| {
                super::super::tests::frame_items_recursive(&p.items)
                    .into_iter()
                    .filter_map(move |f| match f {
                        FrameItem::Text { pos, text, .. } => Some((
                            i,
                            text.to_string(),
                            pos.x.0.to_bits(),
                            pos.y.0.to_bits(),
                        )),
                        _ => None,
                    })
            })
            .collect()
    }
    #[test]
    fn source_segment_reaches_existing_memo_on_fresh_plans() {
        let p = provider();
        let c = input("beta gamma delta");
        let (first, facts) = run(&p, &c, 180.0, 11.0);
        let misses = p.session.stats().1;
        let (second, again) = run(&p, &c, 180.0, 11.0);
        assert_eq!(observe(&first), observe(&second));
        assert_eq!(facts, again);
        assert!(!facts.is_empty());
        assert!(
            misses > 0 && p.session.stats().0 > 0,
            "closed pure SourcePlan segment never reached memo: {:?}",
            p.session.stats()
        );
    }
    #[test]
    fn source_segment_invalidates_text_width_size_and_provider() {
        let mut p = provider();
        let _ = run(&p, &input("beta gamma delta"), 180.0, 11.0);
        for (word, width, size) in [
            ("changed gamma delta", 180.0, 11.0),
            ("beta gamma delta", 140.0, 11.0),
            ("beta gamma delta", 180.0, 18.0),
        ] {
            let hits = p.session.stats().0;
            let (warm, facts) = run(&p, &input(word), width, size);
            let cold = provider();
            let (fresh, fresh_facts) = run(&cold, &input(word), width, size);
            assert_eq!(observe(&warm), observe(&fresh));
            assert_eq!(facts, fresh_facts);
            assert_eq!(p.session.stats().0, hits);
        }
        p.identity = MetricIdentity::new();
        let hits = p.session.stats().0;
        let _ = run(&p, &input("beta gamma delta"), 180.0, 11.0);
        assert_eq!(p.session.stats().0, hits);
    }
    #[test]
    fn source_segment_preserves_changed_origin_and_opaque_neighbors() {
        use crate::entities::{file_id::FileId, span::Span};
        let p = provider();
        let id = FileId::from_raw(std::num::NonZeroU16::new(41).unwrap());
        let first =
            input("beta gamma delta").with_source_span(Span::from_range(id, 0..10));
        let (a, facts) = run(&p, &first, 180.0, 11.0);
        let hits = p.session.stats().0;
        let second =
            input("beta gamma delta").with_source_span(Span::from_range(id, 20..40));
        let (b, next) = run(&p, &second, 180.0, 11.0);
        assert_eq!(observe(&a), observe(&b));
        assert_eq!(facts, next);
        assert!(p.session.stats().0 > hits);
        assert_eq!(first.source_span(), Span::from_range(id, 0..10));
        assert_eq!(second.source_span(), Span::from_range(id, 20..40));
    }
    #[test]
    fn source_segment_rejects_unbounded_initial_and_terminal_fragments() {
        for c in [
            Content::sequence(vec![
                Content::metadata(Value::Str("opaque initial paragraph".into())),
                Content::text("Alpha"),
                Content::Space,
                Content::text("beta gamma"),
                Content::Parbreak,
                Content::metadata(Value::Str("end".into())),
            ]),
            Content::sequence(vec![
                Content::metadata(Value::Str("start".into())),
                Content::Parbreak,
                Content::text("Alpha"),
                Content::Space,
                Content::text("beta gamma"),
            ]),
        ] {
            let p = provider();
            let (a, facts) = run(&p, &c, 180.0, 11.0);
            let (b, next) = run(&p, &c, 180.0, 11.0);
            assert_eq!(observe(&a), observe(&b));
            assert_eq!(facts, next);
            assert_eq!(p.session.stats(), (0, 0, 0));
        }
    }
}

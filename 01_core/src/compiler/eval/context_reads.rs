//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/eval/context_reads.md
//! @prompt-hash 3b7a80ce
//! @layer L1
//! @updated 2026-10-06

use super::*;
use crate::entities::source_result::{Message, MessageArg, MessageKey};

/// Closed vocabulary of causal reads. It is deliberately separate from the
/// language's equality and from the introspector's stores.
#[derive(Clone)]
pub(crate) enum ContextReadRequest {
    CounterFold {
        key: crate::entities::counter::CounterKey,
    },
    CounterAt {
        key: crate::entities::counter::CounterKey,
        location: crate::entities::location::Location,
    },
    CounterLabelAt {
        key: crate::entities::counter::CounterKey,
        label: crate::entities::label::Label,
    },
    CounterFinal {
        key: crate::entities::counter::CounterKey,
    },
    CounterTotal {
        key: crate::entities::counter::CounterKey,
    },
    CounterResolve {
        value: Value,
    },
    CounterLegacyAt {
        key: String,
        label: crate::entities::label::Label,
    },
    CounterLegacyFinal {
        key: String,
    },
    StateGet {
        state: crate::entities::state::State,
    },
    StateDisplay {
        state: crate::entities::state::State,
    },
    StateAt {
        state: crate::entities::state::State,
        location: crate::entities::location::Location,
    },
    StateFinal {
        state: crate::entities::state::State,
    },
    StateResolveLabel {
        label: crate::entities::label::Label,
    },
    StateLegacyAt {
        key: String,
        label: crate::entities::label::Label,
    },
    StateLegacyFinal {
        key: String,
    },
    Query {
        selector: crate::entities::selector::Selector,
    },
    ReferenceTargetEligibility {
        label: crate::entities::label::Label,
    },
    Locate {
        selector: crate::entities::selector::Selector,
    },
    Here,
    LocationPage {
        location: crate::entities::location::Location,
    },
    LocationPosition {
        location: crate::entities::location::Location,
    },
    LocationPageNumbering {
        location: crate::entities::location::Location,
    },
    OutlineInputs {
        parent_key: i64,
        depth: usize,
        target: crate::entities::elements::outline::OutlineTarget,
    },
    OutlineEntryPage {
        location: crate::entities::location::Location,
    },
    OutlineEntryIndented(Box<OutlineEntryIndentedRead>),
    ContextBlockLocation {
        block: Arc<crate::entities::elements::context_block::ContextBlockElem>,
    },
}

/// Actual ordered inputs consumed by heading-outline synthesis, including absence.
pub(super) fn outline_inputs(
    introspector: &crate::entities::introspector::TagIntrospector,
    parent_key: i64,
    depth: usize,
    target: crate::entities::elements::outline::OutlineTarget,
) -> Value {
    if target != crate::entities::elements::outline::OutlineTarget::Headings {
        return Value::Array(vec![
            figure_outline_inputs(introspector),
            outline_widths(introspector, parent_key),
        ]);
    }
    let headings = introspector
        .headings_for_toc
        .iter()
        .zip(&introspector.outlined_heading_locations)
        .filter_map(|((label, number, _body, level), location)| {
            let source = introspector.elements.get(location)?;
            if *level > depth {
                return None;
            }
            Some(Value::Array(vec![
                Value::Label(label.clone()),
                number
                    .as_ref()
                    .map_or(Value::None, |number| Value::Str(number.clone().into())),
                Value::Int(*level as i64),
                Value::Location(*location),
                Value::Content(source.content().clone()),
            ]))
        })
        .collect();
    Value::Array(vec![Value::Array(headings), outline_widths(introspector, parent_key)])
}

fn outline_widths(
    introspector: &crate::entities::introspector::TagIntrospector,
    parent_key: i64,
) -> Value {
    Value::Array(
        introspector
            .outline_prefix_widths(parent_key)
            .iter()
            .map(|width| width.map_or(Value::None, Value::Float))
            .collect(),
    )
}

/// The figure snapshots a figure outline is synthesized from, in document
/// order: Location, kind name, caption, supplement, fields and the numbers of
/// its kind counter.
fn figure_outline_inputs(
    introspector: &crate::entities::introspector::TagIntrospector,
) -> Value {
    use crate::entities::element_kind::ElementKind;
    use crate::entities::introspector::Introspector;
    let mut locations = introspector
        .kind_index
        .get(&ElementKind::Figure)
        .cloned()
        .unwrap_or_default();
    locations.sort_by_key(|location| introspector.counters.order_key(*location));
    Value::Array(
        locations
            .into_iter()
            .filter_map(|location| {
                let snapshot = introspector.elements.get(&location)?;
                let field = |name: &str| {
                    snapshot
                        .fields()
                        .and_then(|fields| fields.get(name))
                        .cloned()
                        .unwrap_or(Value::None)
                };
                let numbers = match field("counter") {
                    Value::Counter(counter) => introspector
                        .counter_values_at(&counter.key, location)
                        .map(|values| {
                            values.iter().map(|value| Value::Int(*value as i64)).collect()
                        })
                        .unwrap_or_default(),
                    _ => Vec::new(),
                };
                let mut element = snapshot.content().source_body();
                while let Content::Located(located) = element {
                    element = located.body.source_body();
                }
                let Content::Figure(figure) = element else { return None };
                let kind = match &figure.resolved_kind {
                    Some(crate::entities::elements::figure::FigureKind::Element(
                        func,
                    )) => func.name().map_or(Value::None, |name| Value::Str(name.into())),
                    Some(crate::entities::elements::figure::FigureKind::Name(name)) => {
                        Value::Str(name.clone())
                    }
                    None => Value::None,
                };
                let content = |body: Option<&Content>| {
                    body.map_or(Value::None, |body| Value::Content(body.clone()))
                };
                Some(Value::Array(vec![
                    Value::Location(location),
                    kind,
                    content(figure.caption.as_ref()),
                    content(figure.resolved_supplement.as_ref().and_then(Option::as_ref)),
                    field("numbering"),
                    field("outlined"),
                    Value::Array(numbers),
                ]))
            })
            .collect(),
    )
}

pub(super) fn context_block_location(
    introspector: &crate::entities::introspector::TagIntrospector,
    block: &crate::entities::elements::context_block::ContextBlockElem,
    base: Option<crate::entities::location::Location>,
) -> Value {
    let base = base.map_or(0, |base| introspector.counters.order_key(base));
    introspector
        .kind_index
        .get(&crate::entities::element_kind::ElementKind::ContextBlock)
        .into_iter()
        .flatten()
        .copied()
        .filter(|location| {
            introspector.elements.get(location).is_some_and(|entry| {
                matches!(
                    entry.content(),
                    Content::ContextBlock(other)
                        if same_context_closure(&other.closure, &block.closure)
                )
            })
        })
        .min_by_key(|location| {
            introspector.counters.order_key(*location).wrapping_sub(base)
        })
        .map_or(Value::None, Value::Location)
}

fn same_context_closure(
    left: &crate::entities::func::Func,
    right: &crate::entities::func::Func,
) -> bool {
    use crate::entities::func::FuncRepr;
    if left == right {
        return true;
    }
    let (FuncRepr::Closure(left), FuncRepr::Closure(right)) = (left.repr(), right.repr())
    else {
        return false;
    };
    left.body.span() == right.body.span()
        && left.captured.len() == right.captured.len()
        && left.captured.iter().zip(right.captured.iter()).all(
            |((left_name, left_value), (right_name, right_value))| {
                left_name == right_name && left_value.value() == right_value.value()
            },
        )
}

#[derive(Clone)]
pub(crate) struct OutlineEntryIndentedRead {
    entry: crate::entities::content::Content,
    prefix: Value,
    inner: Value,
    gap: crate::entities::layout_types::Length,
}

impl ContextReadRequest {
    pub(crate) fn outline_entry_indented(
        entry: crate::entities::content::Content,
        prefix: Value,
        inner: Value,
        gap: crate::entities::layout_types::Length,
    ) -> Self {
        Self::OutlineEntryIndented(Box::new(OutlineEntryIndentedRead {
            entry,
            prefix,
            inner,
            gap,
        }))
    }
}

#[derive(Clone)]
pub(super) struct ContextRead {
    request: ContextReadRequest,
    span: Span,
    current_file: Option<FileId>,
    location: Option<crate::entities::location::Location>,
    in_context: bool,
    target: EvalTarget,
    features: crate::entities::compiler_features::Features,
    styles: Arc<StyleChain>,
    show_rules: Arc<[ShowRule]>,
    active_guards: Vec<RuleId>,
    result: SourceResult<Value>,
}

pub(super) struct ContextReads {
    selected: bool,
    replaying: bool,
    styles: StyleChain,
    show_rules: Arc<[ShowRule]>,
    active_guards: Vec<RuleId>,
    current_file: Option<FileId>,
    pub(super) reads: Vec<Arc<ContextRead>>,
}

impl ContextReads {
    pub(super) fn new() -> Self {
        Self {
            selected: false,
            replaying: false,
            styles: StyleChain::default_chain(),
            show_rules: Arc::from([]),
            active_guards: Vec::new(),
            current_file: None,
            reads: Vec::new(),
        }
    }
}

// A private proof only for the generated producer's exact eligibility payload.
// Generic Func/Counter observation deliberately remains unchanged.
fn reference_eligibility_relation(
    left: &SourceResult<Value>,
    right: &SourceResult<Value>,
) -> ObservationRelation {
    fn figure_kind(
        value: &Value,
    ) -> Option<(
        crate::entities::elements::figure::FigureKind,
        &crate::entities::func::Func,
    )> {
        let Value::Counter(counter) = value else {
            return None;
        };
        let crate::entities::counter::CounterKey::Selector(
            crate::entities::selector::Selector::Element { function, fields },
        ) = &counter.key
        else {
            return None;
        };
        let crate::entities::func::FuncRepr::Native(native) = function.repr() else {
            return None;
        };
        let expected: fn(
            &mut EvalContext,
            &crate::entities::args::Args,
            &dyn World,
            FileId,
        ) -> SourceResult<Value> = crate::compiler::stdlib::native_figure;
        if !std::ptr::fn_addr_eq(native.call, expected)
            || fields.len() != 1
            || fields[0].0 != "kind"
        {
            return None;
        }
        let kind = crate::compiler::realize::figure_kind::kind_from_value(
            &fields[0].1,
            Span::detached(),
        )
        .ok()
        .flatten()?;
        Some((kind, function))
    }
    if let (Ok(Value::Array(a)), Ok(Value::Array(b))) = (left, right) {
        if let ([al, ak, ab], [bl, bk, bb]) = (a.as_slice(), b.as_slice()) {
            let exact_slots = matches!(al, Value::None | Value::Location(_))
                && matches!(bl, Value::None | Value::Location(_))
                && matches!(ab, Value::Bool(_))
                && matches!(bb, Value::Bool(_));
            if exact_slots {
                if let (Some((ak, af)), Some((bk, bf))) =
                    (figure_kind(ak), figure_kind(bk))
                {
                    let comparisons = [
                        al.observation_relation(bl),
                        ab.observation_relation(bb),
                        ak.observation_relation(&bk),
                        af.observation_relation(bf),
                        af.diagnostic_span().observation_relation(&bf.diagnostic_span()),
                    ];
                    if comparisons.contains(&ObservationRelation::Different) {
                        return ObservationRelation::Different;
                    }
                    if comparisons.contains(&ObservationRelation::Unproven) {
                        return ObservationRelation::Unproven;
                    }
                    return ObservationRelation::Same;
                }
            }
        }
    }
    left.observation_relation(right)
}

impl EvalContext {
    pub(crate) fn replace_context_read_styles(&self, styles: StyleChain) -> StyleChain {
        std::mem::replace(&mut self.context_reads.borrow_mut().styles, styles)
    }

    pub(crate) fn replace_context_read_rules(
        &self,
        rules: Arc<[ShowRule]>,
        guards: Vec<RuleId>,
    ) -> (Arc<[ShowRule]>, Vec<RuleId>) {
        let mut log = self.context_reads.borrow_mut();
        (
            std::mem::replace(&mut log.show_rules, rules),
            std::mem::replace(&mut log.active_guards, guards),
        )
    }

    pub(crate) fn replace_context_read_file(
        &self,
        file: Option<FileId>,
    ) -> Option<FileId> {
        std::mem::replace(&mut self.context_reads.borrow_mut().current_file, file)
    }

    pub(crate) fn mark_filtered_counter_read(
        &self,
        key: &crate::entities::counter::CounterKey,
    ) {
        fn contains_element(selector: &crate::entities::selector::Selector) -> bool {
            use crate::entities::selector::Selector;
            match selector {
                Selector::NativeElement(_) | Selector::Element { .. } => true,
                Selector::And(items) | Selector::Or(items) => {
                    items.iter().any(contains_element)
                }
                Selector::Where { base, .. } => contains_element(base),
                Selector::Within { base, ancestor } => {
                    contains_element(base) || contains_element(ancestor)
                }
                Selector::Before { base, end, .. } => {
                    contains_element(base) || contains_element(end)
                }
                Selector::After { base, start, .. } => {
                    contains_element(base) || contains_element(start)
                }
                Selector::Kind(_)
                | Selector::Label(_)
                | Selector::Location(_)
                | Selector::Regex(_) => false,
            }
        }
        if let crate::entities::counter::CounterKey::Selector(selector) = key {
            if contains_element(selector) {
                self.context_reads.borrow_mut().selected = true;
            }
        }
    }

    pub(crate) fn observe_context_read(
        &self,
        request: ContextReadRequest,
        span: Span,
        result: SourceResult<Value>,
    ) -> SourceResult<Value> {
        let mut log = self.context_reads.borrow_mut();
        if !log.replaying {
            let styles = Arc::new(log.styles.clone());
            let current_file = log.current_file;
            let show_rules = log.show_rules.clone();
            let active_guards = log.active_guards.clone();
            log.reads.push(Arc::new(ContextRead {
                request,
                span,
                current_file,
                location: self.current_location,
                in_context: self.in_context,
                target: self.target,
                features: self.features,
                styles,
                show_rules,
                active_guards,
                result: result.clone(),
            }));
        }
        result
    }

    pub fn has_filtered_counter_reads(&self) -> bool {
        self.context_reads.borrow().selected
    }

    pub fn has_context_reads(&self) -> bool {
        !self.context_reads.borrow().reads.is_empty()
    }
    /// P1493 — indica demanda causal efetivamente observada por posição HTML.
    #[doc(hidden)]
    pub fn has_location_position_reads(&self) -> bool {
        self.context_reads.borrow().reads.iter().any(|read| {
            matches!(&read.request, ContextReadRequest::LocationPosition { .. })
        })
    }

    fn replay_context_read(
        &self,
        read: &Arc<ContextRead>,
        candidate: &crate::entities::introspector::TagIntrospector,
        engine: &mut Engine<'_>,
    ) -> SourceResult<Value> {
        let mut ctx = EvalContext::new();
        ctx.introspector = candidate.clone();
        ctx.current_location = read.location;
        ctx.in_context = read.in_context;
        ctx.target = read.target;
        ctx.features = read.features;
        ctx.full_error = self.full_error;
        ctx.max_loop_iterations = self.max_loop_iterations;
        ctx.context_reads.borrow_mut().replaying = true;
        ctx.replace_context_read_styles((*read.styles).clone());
        let mut styles = (*read.styles).clone();
        let mut rules = read.show_rules.clone();
        let mut guards = read.active_guards.clone();
        let mut sink = Sink::new();
        let mut sink_tracked = sink.track_mut();
        let mut transaction = Engine {
            world: engine.world,
            font_metrics: engine.font_metrics,
            route: engine.route,
            styles: &mut styles,
            show_rules: &mut rules,
            active_guards: &mut guards,
            current_file: read.current_file.unwrap_or(engine.current_file),
            sink: &mut sink_tracked,
        };
        use ContextReadRequest::*;
        let result = match &read.request {
            CounterFold { .. }
            | CounterAt { .. }
            | CounterLabelAt { .. }
            | CounterFinal { .. }
            | CounterTotal { .. }
            | CounterResolve { .. }
            | CounterLegacyAt { .. }
            | CounterLegacyFinal { .. } => {
                crate::compiler::stdlib::counter::replay_context_read(
                    &read.request,
                    &mut ctx,
                    &mut transaction,
                    read.span,
                )
            }
            StateGet { .. }
            | StateDisplay { .. }
            | StateAt { .. }
            | StateFinal { .. }
            | StateResolveLabel { .. }
            | StateLegacyAt { .. }
            | StateLegacyFinal { .. } => {
                crate::compiler::stdlib::state::replay_context_read(
                    &read.request,
                    &mut ctx,
                    &mut transaction,
                    read.span,
                )
            }
            ReferenceTargetEligibility { label } => {
                crate::compiler::realize::reference_supplements::observe_target_eligibility(
                    &ctx, label, read.span,
                )
            }
            Query { selector } | Locate { selector } => {
                ctx.in_context = true;
                let mut args = crate::entities::args::Args::positional(Vec::new());
                args.span = read.span;
                args.items.push(Value::Selector(selector.clone()));
                let call = if matches!(read.request, Query { .. }) {
                    crate::compiler::stdlib::native_query
                } else {
                    crate::compiler::stdlib::native_locate
                };
                call(&mut ctx, &args, transaction.world, transaction.current_file)
            }
            Here => {
                let mut args = crate::entities::args::Args::positional(Vec::new());
                args.span = read.span;
                crate::compiler::stdlib::native_here(
                    &mut ctx,
                    &args,
                    transaction.world,
                    transaction.current_file,
                )
            }
            LocationPage { location } => call_dispatch::eval_location_method(
                *location, "page", &mut ctx, read.span,
            ),
            LocationPosition { location } => call_dispatch::eval_location_method(
                *location, "position", &mut ctx, read.span,
            ),
            LocationPageNumbering { location } => call_dispatch::eval_location_method(
                *location,
                "page-numbering",
                &mut ctx,
                read.span,
            ),
            OutlineInputs { parent_key, depth, target } => {
                Ok(outline_inputs(candidate, *parent_key, *depth, *target))
            }
            ContextBlockLocation { block } => {
                Ok(context_block_location(candidate, block, read.location))
            }
            OutlineEntryPage { location } => {
                let mut scopes = crate::compiler::scopes::Scopes::new(None);
                crate::compiler::stdlib::realize_outline_entry_page(
                    *location,
                    read.span,
                    &mut scopes,
                    &mut ctx,
                    &mut transaction,
                )
            }
            OutlineEntryIndented(payload) => {
                let OutlineEntryIndentedRead { entry, prefix, inner, gap } =
                    payload.as_ref();
                let mut scopes = crate::compiler::scopes::Scopes::new(None);
                let mut named = indexmap::IndexMap::default();
                named.insert("gap".into(), Value::Length(*gap));
                let args = crate::entities::args::Args::from_parts(
                    vec![Value::Content(entry.clone()), prefix.clone(), inner.clone()],
                    named,
                    read.span,
                );
                crate::compiler::stdlib::native_outline_entry_indented(
                    &mut ctx,
                    &args,
                    transaction.world,
                    transaction.current_file,
                    &mut scopes,
                    &mut transaction,
                )
            }
        };
        result
    }

    pub fn context_reads_valid_for(
        &self,
        candidate: &crate::entities::introspector::TagIntrospector,
        engine: &mut Engine<'_>,
    ) -> SourceResult<bool> {
        let reads = self.context_reads.borrow().reads.clone();
        let mut valid = true;
        for read in &reads {
            let result = self.replay_context_read(read, candidate, engine);
            let relation = if matches!(
                &read.request,
                ContextReadRequest::ReferenceTargetEligibility { .. }
            ) {
                reference_eligibility_relation(&read.result, &result)
            } else {
                read.result.observation_relation(&result)
            };
            if relation != ObservationRelation::Same {
                valid = false;
                break;
            }
        }
        Ok(valid)
    }

    pub fn context_nonconvergence_diagnostics(
        &self,
        history: &[crate::entities::introspector::TagIntrospector],
        engine: &mut Engine<'_>,
    ) -> SourceResult<Vec<SourceDiagnostic>> {
        if history.len() < 2 {
            return Ok(Vec::new());
        }
        let reads = self.context_reads.borrow().reads.clone();
        let mut diagnostics = Vec::new();
        for read in &reads {
            // Fullfold and lookup-resolution are dependencies of projections,
            // not additional user-facing value queries.
            let (name, counter) = match &read.request {
                ContextReadRequest::CounterAt { key, .. }
                | ContextReadRequest::CounterLabelAt { key, .. }
                | ContextReadRequest::CounterFinal { key }
                | ContextReadRequest::CounterTotal { key } => {
                    let name = match key {
                        crate::entities::counter::CounterKey::Page => None,
                        _ => Some(format!(
                            "`{}`",
                            repr::repr_value(&Value::Counter(
                                crate::entities::counter::Counter { key: key.clone() }
                            ))
                        )),
                    };
                    (name, true)
                }
                ContextReadRequest::StateGet { state }
                | ContextReadRequest::StateDisplay { state }
                | ContextReadRequest::StateAt { state, .. }
                | ContextReadRequest::StateFinal { state } => (
                    Some(format!(
                        "`state({})`",
                        repr::repr_value(&Value::Str(state.key.clone()))
                    )),
                    false,
                ),
                ContextReadRequest::CounterFold { .. }
                | ContextReadRequest::CounterResolve { .. }
                | ContextReadRequest::CounterLegacyAt { .. }
                | ContextReadRequest::CounterLegacyFinal { .. }
                | ContextReadRequest::StateResolveLabel { .. }
                | ContextReadRequest::StateLegacyAt { .. }
                | ContextReadRequest::StateLegacyFinal { .. }
                | ContextReadRequest::ReferenceTargetEligibility { .. }
                | ContextReadRequest::Query { .. }
                | ContextReadRequest::Locate { .. }
                | ContextReadRequest::Here
                | ContextReadRequest::LocationPage { .. }
                | ContextReadRequest::LocationPosition { .. }
                | ContextReadRequest::LocationPageNumbering { .. }
                | ContextReadRequest::OutlineEntryPage { .. }
                | ContextReadRequest::OutlineInputs { .. }
                | ContextReadRequest::ContextBlockLocation { .. } => continue,
                ContextReadRequest::OutlineEntryIndented(_) => continue,
            };
            let projections: Vec<_> = history
                .iter()
                .map(|snapshot| self.replay_context_read(read, snapshot, engine))
                .collect();
            let last = projections.len() - 1;
            if projections[last - 1].observation_relation(&projections[last])
                != ObservationRelation::Different
            {
                continue;
            }
            let mut hint = String::new();
            for (index, projection) in projections.iter().enumerate() {
                let iteration = if index == last {
                    "final".to_owned()
                } else {
                    format!("run {}", index + 1)
                };
                let rendered = match projection {
                    Ok(Value::Array(values)) if counter => {
                        values.iter().map(repr::repr_value).collect::<Vec<_>>().join(", ")
                    }
                    Ok(value) if counter => repr::repr_value(value),
                    Ok(value) => format!("`{}`", repr::repr_value(value)),
                    Err(_) => "(errored)".to_owned(),
                };
                hint.push_str(&format!("\n- {iteration}: {rendered}"));
            }
            let message = match name {
                Some(name) => Message::new(
                    MessageKey::ValueDidNotConverge,
                    vec![MessageArg::Text(name)],
                ),
                None => Message::new(MessageKey::PageCounterDidNotConverge, vec![]),
            };
            let mut diagnostic = SourceDiagnostic::warning(read.span, message).with_hint(
                Message::new(MessageKey::ObservedValues, vec![MessageArg::Text(hint)]),
            );
            if !counter {
                diagnostic = diagnostic
                    .with_hint(Message::new(MessageKey::SeeStateConvergence, vec![]));
            }
            diagnostics.push(diagnostic);
        }
        Ok(diagnostics)
    }
}

#[cfg(test)]
mod smoke {
    #[test]
    fn modulo_compila_e_carrega() {}
}

#[cfg(test)]
mod storage_budget_tests {
    use super::*;

    fn eligibility_key(
        kind: crate::entities::func::Func,
        function: crate::entities::func::Func,
    ) -> SourceResult<Value> {
        use crate::entities::{
            counter::{Counter, CounterKey},
            selector::Selector,
        };
        Ok(Value::Array(vec![
            Value::None,
            Value::Counter(Counter {
                key: CounterKey::Selector(Selector::Element {
                    function,
                    fields: vec![("kind".into(), Value::Func(kind))].into(),
                }),
            }),
            Value::Bool(false),
        ]))
    }

    fn eligibility_span() -> Span {
        Span::from_range(FileId::from_raw(std::num::NonZeroU16::new(1).unwrap()), 9..12)
    }

    #[test]
    fn context_block_location_picks_the_nearest_matching_block_from_the_base() {
        use crate::entities::element_kind::ElementKind;
        use crate::entities::elements::context_block::ContextBlockElem;
        use crate::entities::func::Func;
        use crate::entities::value::IntrospectedContent;
        let ours = Func::native("ours", |_, _, _, _| Ok(Value::None));
        let other = Func::native("other", |_, _, _, _| Ok(Value::None));
        let block = |closure: &Func| ContextBlockElem { id: 0, closure: closure.clone() };
        let mut locator = crate::entities::locator::Locator::new();
        let locations = [locator.next(), locator.next(), locator.next()];
        let mut introspector = crate::entities::introspector::TagIntrospector::empty();
        introspector
            .kind_index
            .insert(ElementKind::ContextBlock, locations.to_vec());
        for (location, closure) in locations.iter().zip([&ours, &other, &ours]) {
            introspector.elements.insert(
                *location,
                IntrospectedContent::new(
                    Content::ContextBlock(Arc::new(block(closure))),
                    None,
                ),
            );
        }
        let target = block(&ours);
        assert_eq!(
            context_block_location(&introspector, &target, None),
            Value::Location(locations[0])
        );
        assert_eq!(
            context_block_location(&introspector, &target, Some(locations[1])),
            Value::Location(locations[2])
        );
        assert_eq!(
            context_block_location(&introspector, &block(&other), Some(locations[2])),
            Value::Location(locations[1])
        );
    }

    #[test]
    fn reached_read_is_reported_even_when_its_result_failed() {
        let ctx = EvalContext::new();
        assert!(!ctx.has_context_reads());
        let failed: SourceResult<Value> = Err(vec![SourceDiagnostic::error(
            Span::detached(),
            Message::plain(MessageKey::ContextualStabilityUnverified),
        )]);
        let _ =
            ctx.observe_context_read(ContextReadRequest::Here, Span::detached(), failed);
        assert!(ctx.has_context_reads());
        assert!(!ctx.has_filtered_counter_reads());
    }

    #[test]
    fn figure_reference_eligibility_retains_kind_diagnostic_origin() {
        use crate::entities::func::Func;
        let kind = Func::element("raw.line", Arc::new(|_| Ok(Content::Empty)));
        let changed = kind.clone().with_diagnostic_span(eligibility_span());
        let function = Func::native("figure", crate::compiler::stdlib::native_figure);
        let original = eligibility_key(kind, function.clone());
        let changed = eligibility_key(changed, function);
        assert_eq!(
            reference_eligibility_relation(&original, &changed),
            ObservationRelation::Different
        );
    }

    #[test]
    fn figure_reference_eligibility_retains_native_kind_name_and_namespace() {
        use crate::entities::func::Func;
        let kind = Func::native("raw", crate::compiler::stdlib::native_raw);
        let function = Func::native("figure", crate::compiler::stdlib::native_figure);
        let original = eligibility_key(kind, function.clone());
        let renamed = eligibility_key(
            Func::native("alias", crate::compiler::stdlib::native_raw),
            function.clone(),
        );
        assert_eq!(
            reference_eligibility_relation(&original, &renamed),
            ObservationRelation::Different
        );
        let namespaced = eligibility_key(
            Func::native_with_namespace(
                "raw",
                crate::compiler::stdlib::native_raw,
                Arc::new(crate::entities::scope::Scope::new()),
            ),
            function,
        );
        assert_eq!(
            reference_eligibility_relation(&original, &namespaced),
            ObservationRelation::Different
        );
    }

    #[test]
    fn figure_reference_eligibility_retains_selector_function_metadata() {
        use crate::entities::func::Func;
        let kind = Func::element("raw.line", Arc::new(|_| Ok(Content::Empty)));
        let function = Func::native("figure", crate::compiler::stdlib::native_figure);
        let original = eligibility_key(kind.clone(), function.clone());
        let changed = [
            Func::native("alias", crate::compiler::stdlib::native_figure),
            Func::native_with_namespace(
                "figure",
                crate::compiler::stdlib::native_figure,
                Arc::new(crate::entities::scope::Scope::new()),
            ),
            function.with_diagnostic_span(eligibility_span()),
        ];
        for function in changed {
            assert_eq!(
                reference_eligibility_relation(
                    &original,
                    &eligibility_key(kind.clone(), function)
                ),
                ObservationRelation::Different
            );
        }
    }

    #[test]
    fn figure_reference_eligibility_rejects_malformed_projection_slot_proofs() {
        use crate::entities::func::Func;
        let kind = Func::element("raw.line", Arc::new(|_| Ok(Content::Empty)));
        let original = eligibility_key(
            kind,
            Func::native("figure", crate::compiler::stdlib::native_figure),
        );
        let Ok(Value::Array(fields)) = original else { unreachable!() };
        for malformed in [
            vec![Value::Int(0), fields[1].clone(), fields[2].clone()],
            vec![fields[0].clone(), fields[1].clone(), Value::Int(0)],
        ] {
            let malformed = Ok(Value::Array(malformed));
            assert_eq!(
                malformed.observation_relation(&malformed),
                ObservationRelation::Unproven
            );
            assert_eq!(
                reference_eligibility_relation(&malformed, &malformed),
                ObservationRelation::Unproven
            );
        }
    }

    #[test]
    fn figure_reference_eligibility_proves_only_exact_typed_kind_keys() {
        use crate::entities::{
            counter::{Counter, CounterKey},
            elements::figure::FigureKind,
            func::Func,
            selector::Selector,
        };
        fn projection(key: Value) -> SourceResult<Value> {
            Ok(Value::Array(vec![Value::None, key, Value::Bool(false)]))
        }
        let kind = Func::element("raw.line", Arc::new(|_| Ok(Content::Empty)));
        let key = Value::Counter(Counter {
            key: crate::compiler::introspect::figure_counters::figure_counter_key(
                &FigureKind::Element(kind.clone()),
            ),
        });
        let a = projection(key.clone());
        assert_eq!(a.observation_relation(&a), ObservationRelation::Unproven);
        assert_eq!(
            reference_eligibility_relation(&a, &projection(key.clone())),
            ObservationRelation::Same
        );
        let homonym = Func::element("raw.line", Arc::new(|_| Ok(Content::Empty)));
        let different = projection(Value::Counter(Counter {
            key: crate::compiler::introspect::figure_counters::figure_counter_key(
                &FigureKind::Element(homonym),
            ),
        }));
        assert_eq!(
            reference_eligibility_relation(&a, &different),
            ObservationRelation::Different
        );
        let none = projection(Value::None);
        assert_eq!(
            reference_eligibility_relation(&a, &none),
            ObservationRelation::Different
        );
        assert_eq!(
            reference_eligibility_relation(&none, &a),
            ObservationRelation::Different
        );
        let changed_bib =
            Ok(Value::Array(vec![Value::None, key.clone(), Value::Bool(true)]));
        assert_eq!(
            reference_eligibility_relation(&a, &changed_bib),
            ObservationRelation::Different
        );
        let mut locator = crate::entities::locator::Locator::new();
        let changed_location = Ok(Value::Array(vec![
            Value::Location(locator.next()),
            key.clone(),
            Value::Bool(false),
        ]));
        assert_eq!(
            reference_eligibility_relation(&a, &changed_location),
            ObservationRelation::Different
        );
        let opaque = projection(Value::Counter(Counter {
            key: CounterKey::Selector(Selector::Element {
                function: kind,
                fields: vec![("kind".into(), Value::Str("raw".into()))].into(),
            }),
        }));
        assert_eq!(
            reference_eligibility_relation(&opaque, &opaque),
            ObservationRelation::Unproven
        );
        let malformed = Ok(Value::Array(vec![key]));
        assert_eq!(
            reference_eligibility_relation(&malformed, &malformed),
            ObservationRelation::Unproven
        );
    }

    #[test]
    fn context_read_request_fits_common_value_budget() {
        let request_bytes = std::mem::size_of::<ContextReadRequest>();
        let record_bytes = std::mem::size_of::<ContextRead>();
        let budget =
            std::mem::size_of::<Value>() + std::mem::align_of::<ContextReadRequest>();
        eprintln!("context-read-size request={request_bytes} record={record_bytes} budget={budget}");
        assert!(
            request_bytes <= budget,
            "request storage {request_bytes} exceeds common-value budget {budget}; record={record_bytes}",
        );
    }
}

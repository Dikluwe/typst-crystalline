//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/eval/call_dispatch/value_methods.md
//! @prompt-hash 0d52ec85
//! @layer L1
//! @updated 2026-09-30

use super::*;

pub(crate) fn take_p1339_self(args: &Args) -> SourceResult<(Value, Span, Args)> {
    let occurrences = args.occurrence_sequence();
    if let Some(arg) = occurrences.iter().find(|arg| arg.name.is_none()) {
        let mut rest = args.clone();
        rest.remove_positional(0);
        let span = if arg.value_span.is_detached() { args.span } else { arg.value_span };
        return Ok((arg.value.clone(), span, rest));
    }
    if let Some(arg) = occurrences.iter().find(|arg| arg.name.as_deref() == Some("self"))
    {
        let span = if arg.span.is_detached() { args.span } else { arg.span };
        return Err(vec![positional_named_diag(span, "self")]);
    }
    Err(missing_arg_diags(args.span, "self"))
}

pub(super) fn angle_conversion(args: &Args, degrees: bool) -> SourceResult<Value> {
    let (receiver, span, rest) = take_p1339_self(args)?;
    let Value::Angle(angle) = receiver else {
        return Err(found_diags(span, &["angle"], &receiver));
    };
    if let Some(arg) = rest.occurrence_sequence().first() {
        let span = if arg.span.is_detached() { args.span } else { arg.span };
        return Err(vec![match arg.name.as_ref() {
            Some(name) => unexpected_named_diag(span, name),
            None => unexpected_arg_diag(span),
        }]);
    }
    Ok(Value::Float(if degrees { angle.to_deg() } else { angle.to_rad() }))
}

pub(super) fn angle_deg_static(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _file: crate::entities::file_id::FileId,
) -> SourceResult<Value> {
    angle_conversion(args, true)
}

pub(super) fn angle_rad_static(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _file: crate::entities::file_id::FileId,
) -> SourceResult<Value> {
    angle_conversion(args, false)
}

pub(super) fn function_with_static(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _file: crate::entities::file_id::FileId,
) -> SourceResult<Value> {
    let (receiver, span, rest) = take_p1339_self(args)?;
    let Value::Func(function) = receiver else {
        return Err(found_diags(span, &["function"], &receiver));
    };
    Ok(function_with(function, rest))
}

pub(super) fn function_with(function: Func, args: Args) -> Value {
    Value::Func(function.with(args))
}

pub(super) fn p1284_no_args(args: &Args) -> SourceResult<()> {
    if !args.items.is_empty() || !args.named.is_empty() {
        return Err(unexpected_arg_diags(args.span));
    }
    Ok(())
}

pub(super) fn p1284_static_call(
    method: &str,
    args: &Args,
    scopes: &mut Scopes<'_>,
    ctx: &mut EvalContext,
    engine: &mut Engine<'_>,
) -> SourceResult<Value> {
    let Some(target) = args.items.first() else {
        return Err(missing_arg_diags(args.span, "self"));
    };
    let mut rest = args.clone();
    rest.remove_positional(0);
    // The selector functions take any selectable value as their receiver.
    let target = match (method, target) {
        ("and" | "or" | "within" | "before" | "after", value)
            if !matches!(value, Value::Selector(_)) =>
        {
            bindings::value_to_query_selector(value)
                .map_or(value.clone(), Value::Selector)
        }
        (_, value) => value.clone(),
    };
    dispatch_p1284_value_method(target, method, rest, scopes, ctx, engine)
}

macro_rules! p1284_static {
    ($rust:ident, $method:literal) => {
        pub(super) fn $rust(
            ctx: &mut EvalContext,
            args: &Args,
            _world: &dyn crate::contracts::world::World,
            _file: crate::entities::file_id::FileId,
            scopes: &mut Scopes<'_>,
            engine: &mut Engine<'_>,
        ) -> SourceResult<Value> {
            p1284_static_call($method, args, scopes, ctx, engine)
        }
    };
}

p1284_static!(direction_axis_static, "axis");
p1284_static!(direction_end_static, "end");
p1284_static!(direction_inv_static, "inv");
p1284_static!(direction_sign_static, "sign");
p1284_static!(direction_start_static, "start");
p1284_static!(alignment_axis_static, "axis");
p1284_static!(alignment_inv_static, "inv");
p1284_static!(duration_days_static, "days");
p1284_static!(duration_hours_static, "hours");
p1284_static!(duration_minutes_static, "minutes");
p1284_static!(duration_seconds_static, "seconds");
p1284_static!(duration_weeks_static, "weeks");
p1284_static!(length_pt_static, "pt");
p1284_static!(length_mm_static, "mm");
p1284_static!(length_cm_static, "cm");
p1284_static!(length_inches_static, "inches");
p1284_static!(length_to_absolute_static, "to-absolute");
p1284_static!(selector_and_static, "and");
p1284_static!(selector_or_static, "or");
p1284_static!(selector_within_static, "within");
p1284_static!(selector_before_static, "before");
p1284_static!(selector_after_static, "after");
p1284_static!(state_at_static, "at");
p1284_static!(state_final_static, "final");
p1284_static!(state_get_static, "get");
p1284_static!(state_update_static, "update");
p1284_static!(location_page_static, "page");
p1284_static!(location_page_numbering_static, "page-numbering");
p1284_static!(location_position_static, "position");

pub(super) fn direction_from(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _file: crate::entities::file_id::FileId,
    _scopes: &mut Scopes<'_>,
    _engine: &mut Engine<'_>,
) -> SourceResult<Value> {
    direction_from_to(args, false)
}

pub(super) fn direction_to(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _file: crate::entities::file_id::FileId,
    _scopes: &mut Scopes<'_>,
    _engine: &mut Engine<'_>,
) -> SourceResult<Value> {
    direction_from_to(args, true)
}

pub(super) fn direction_from_to(args: &Args, to: bool) -> SourceResult<Value> {
    use crate::entities::dir::Dir;
    use crate::entities::layout_types::{HAlign, VAlign};
    if args.items.is_empty() {
        return Err(missing_arg_diags(args.span, "side"));
    }
    if args.items.len() > 1 {
        return Err(unexpected_arg_diags(args.span));
    }
    if let Some(name) = args.named.keys().next() {
        return Err(vec![unexpected_named_diag(args.span, name)]);
    }
    let direction = match &args.items[0] {
        Value::Align(align) => match (align.h, align.v, to) {
            (Some(HAlign::Left), None, false) => Dir::LTR,
            (Some(HAlign::Right), None, false) => Dir::RTL,
            (None, Some(VAlign::Top), false) => Dir::TTB,
            (None, Some(VAlign::Bottom), false) => Dir::BTT,
            (Some(HAlign::Right), None, true) => Dir::LTR,
            (Some(HAlign::Left), None, true) => Dir::RTL,
            (None, Some(VAlign::Bottom), true) => Dir::TTB,
            (None, Some(VAlign::Top), true) => Dir::BTT,
            _ => {
                return Err(key_diags(
                    args.span,
                    MessageKey::CannotConvertAlignmentToSide,
                    vec![],
                ));
            }
        },
        other => {
            return Err(found_diags(args.span, &["alignment"], other));
        }
    };
    Ok(Value::Dir(direction))
}

pub(super) fn dispatch_p1284_value_method(
    target: Value,
    method: &str,
    args: Args,
    _scopes: &mut Scopes<'_>,
    ctx: &mut EvalContext,
    engine: &mut Engine<'_>,
) -> SourceResult<Value> {
    use crate::entities::dir::Dir;
    use crate::entities::layout_types::{Abs, Align2D, HAlign, Length, VAlign};

    let inverse_h = |h| match h {
        HAlign::Left => HAlign::Right,
        HAlign::Right => HAlign::Left,
        HAlign::Start => HAlign::End,
        HAlign::End => HAlign::Start,
        HAlign::Center => HAlign::Center,
    };
    let inverse_v = |v| match v {
        VAlign::Top => VAlign::Bottom,
        VAlign::Bottom => VAlign::Top,
        VAlign::Horizon => VAlign::Horizon,
    };

    match target {
        Value::Dir(direction) => {
            p1284_no_args(&args)?;
            Ok(match method {
                "axis" => Value::Str(
                    if direction.is_horizontal() { "horizontal" } else { "vertical" }
                        .into(),
                ),
                "sign" => Value::Int(if direction.is_reverse() { -1 } else { 1 }),
                "inv" => Value::Dir(match direction {
                    Dir::LTR => Dir::RTL,
                    Dir::RTL => Dir::LTR,
                    Dir::TTB => Dir::BTT,
                    Dir::BTT => Dir::TTB,
                }),
                "start" | "end" => {
                    let start = method == "start";
                    let alignment = match (direction, start) {
                        (Dir::LTR, true) | (Dir::RTL, false) => {
                            Align2D { h: Some(HAlign::Left), v: None }
                        }
                        (Dir::LTR, false) | (Dir::RTL, true) => {
                            Align2D { h: Some(HAlign::Right), v: None }
                        }
                        (Dir::TTB, true) | (Dir::BTT, false) => {
                            Align2D { h: None, v: Some(VAlign::Top) }
                        }
                        (Dir::TTB, false) | (Dir::BTT, true) => {
                            Align2D { h: None, v: Some(VAlign::Bottom) }
                        }
                    };
                    Value::Align(alignment)
                }
                _ => {
                    return Err(key_diags(
                        args.span,
                        MessageKey::TypeHasNoMethod,
                        vec![
                            MessageArg::Type("direction".to_string()),
                            MessageArg::Name(method.to_string()),
                        ],
                    ));
                }
            })
        }
        Value::Align(alignment) => {
            p1284_no_args(&args)?;
            Ok(match method {
                "axis" => match (alignment.h, alignment.v) {
                    (Some(_), None) => Value::Str("horizontal".into()),
                    (None, Some(_)) => Value::Str("vertical".into()),
                    _ => Value::None,
                },
                "inv" => Value::Align(Align2D {
                    h: alignment.h.map(inverse_h),
                    v: alignment.v.map(inverse_v),
                }),
                _ => {
                    return Err(key_diags(
                        args.span,
                        MessageKey::TypeHasNoMethod,
                        vec![
                            MessageArg::Type("alignment".to_string()),
                            MessageArg::Name(method.to_string()),
                        ],
                    ));
                }
            })
        }
        Value::Duration(duration) => {
            p1284_no_args(&args)?;
            let seconds = duration.nanos as f64 / 1_000_000_000.0;
            Ok(Value::Float(match method {
                "seconds" => seconds,
                "minutes" => seconds / 60.0,
                "hours" => seconds / 3_600.0,
                "days" => seconds / 86_400.0,
                "weeks" => seconds / 604_800.0,
                _ => {
                    return Err(key_diags(
                        args.span,
                        MessageKey::TypeHasNoMethod,
                        vec![
                            MessageArg::Type("duration".to_string()),
                            MessageArg::Name(method.to_string()),
                        ],
                    ));
                }
            }))
        }
        Value::Length(length) => {
            p1284_no_args(&args)?;
            if method == "to-absolute" {
                if !ctx.in_context {
                    return Err(context_required_diags(args.span));
                }
                let points = length.abs.to_pt() + length.em * engine.styles.size();
                return Ok(Value::Length(Length { abs: Abs(points), em: 0.0 }));
            }
            if length.em != 0.0 {
                let repr =
                    crate::compiler::eval::repr::repr_value(&Value::Length(length));
                return Err(vec![key_diag(
                    args.span,
                    MessageKey::LengthEmConversion,
                    vec![MessageArg::Repr(repr), MessageArg::Name(method.to_string())],
                )
                .with_hint(Message::new(MessageKey::TryLengthToAbsolute, vec![]))
                .with_hint(Message::new(
                    MessageKey::TryLengthAbsUnit,
                    vec![MessageArg::Name(method.to_string())],
                ))]);
            }
            let points = length.abs.to_pt();
            Ok(Value::Float(match method {
                "pt" => points,
                // The language converts through its raw scale: 127 per point.
                "mm" => points * 127.0 / 360.0,
                "cm" => points * 127.0 / 3600.0,
                "inches" => points * 127.0 / 9144.0,
                _ => {
                    return Err(key_diags(
                        args.span,
                        MessageKey::TypeHasNoMethod,
                        vec![
                            MessageArg::Type("length".to_string()),
                            MessageArg::Name(method.to_string()),
                        ],
                    ));
                }
            }))
        }
        Value::Selector(base) => {
            if method == "before" || method == "after" {
                return selector_before_after(base, method, args).map(Value::Selector);
            }
            if let Some(name) = args.named.keys().next() {
                return Err(vec![unexpected_named_diag(args.span, name)]);
            }
            match method {
                "and" | "or" => {
                    // As in the language, the receiver follows the others.
                    let mut selectors = Vec::with_capacity(args.items.len() + 1);
                    for value in &args.items {
                        let selector = bindings::value_to_query_selector(value)
                            .ok_or_else(|| {
                                found_diags(
                                    args.span,
                                    &[
                                        "string", "function", "label", "regex",
                                        "location", "selector",
                                    ],
                                    value,
                                )
                            })?;
                        selectors.push(selector);
                    }
                    selectors.push(base);
                    Ok(Value::Selector(if method == "and" {
                        crate::entities::selector::Selector::And(EcoVec::from(selectors))
                    } else {
                        crate::entities::selector::Selector::Or(EcoVec::from(selectors))
                    }))
                }
                "within" => {
                    let [ancestor] = args.items.as_slice() else {
                        return Err(if args.items.is_empty() {
                            missing_arg_diags(args.span, "ancestor")
                        } else {
                            unexpected_arg_diags(args.span)
                        });
                    };
                    let ancestor = bindings::value_to_query_selector(ancestor)
                        .ok_or_else(|| {
                            found_diags(
                                args.span,
                                &["label", "function", "location", "selector"],
                                ancestor,
                            )
                        })?;
                    validate_contextual_selector(&ancestor, args.span)?;
                    Ok(Value::Selector(crate::entities::selector::Selector::Within {
                        base: Box::new(base),
                        ancestor: Box::new(ancestor),
                    }))
                }
                _ => Err(key_diags(
                    args.span,
                    MessageKey::TypeHasNoMethod,
                    vec![
                        MessageArg::Type("selector".to_string()),
                        MessageArg::Name(method.to_string()),
                    ],
                )),
            }
        }
        Value::State(state) => {
            use crate::compiler::stdlib::state::{
                state_at_location, state_final, state_get,
            };
            match method {
                "update" => match args.items.as_slice() {
                    [] => Err(missing_arg_diags(args.span, "update")),
                    [value] => match args.named.keys().next() {
                        None => Ok(crate::compiler::stdlib::state::state_method_update(
                            state.key.clone(),
                            value.clone(),
                        )),
                        Some(name) => Err(vec![unexpected_named_diag(args.span, name)]),
                    },
                    _ => Err(unexpected_arg_diags(args.span)),
                },
                "get" => {
                    p1284_no_args(&args)?;
                    state_get(&state, ctx, engine, args.span)
                }
                "final" => {
                    p1284_no_args(&args)?;
                    state_final(&state, ctx, engine, args.span)
                }
                "at" => match args.items.as_slice() {
                    [] => Err(missing_arg_diags(args.span, "selector")),
                    [Value::Location(location)] => match args.named.keys().next() {
                        None => {
                            state_at_location(&state, *location, ctx, engine, args.span)
                        }
                        Some(name) => Err(vec![unexpected_named_diag(args.span, name)]),
                    },
                    [other] => Err(found_diags(
                        args.span,
                        &["label", "function", "location", "selector"],
                        other,
                    )),
                    _ => Err(unexpected_arg_diags(args.span)),
                },
                _ => Err(key_diags(
                    args.span,
                    MessageKey::TypeHasNoMethod,
                    vec![
                        MessageArg::Type("state".to_string()),
                        MessageArg::Name(method.to_string()),
                    ],
                )),
            }
        }
        Value::Location(location) => {
            p1284_no_args(&args)?;
            eval_location_method(location, method, ctx, args.span)
        }
        other => Err(key_diags(
            args.span,
            MessageKey::TypeHasNoMethod,
            vec![
                MessageArg::Type(vanilla_type_name(&other).to_string()),
                MessageArg::Name(method.to_string()),
            ],
        )),
    }
}

pub(in crate::compiler::eval) fn validate_contextual_selector(
    selector: &crate::entities::selector::Selector,
    span: Span,
) -> SourceResult<()> {
    use crate::entities::selector::Selector;
    match selector {
        Selector::Regex(_) => Err(key_diags(span, MessageKey::TextNotLocatable, vec![])),
        Selector::NativeElement(_) | Selector::Element { .. } => {
            bindings::validate_element_locatability(selector, span)
        }
        Selector::And(children) | Selector::Or(children) => {
            for child in children {
                validate_contextual_selector(child, span)?;
            }
            Ok(())
        }
        Selector::Where { base, .. } => validate_contextual_selector(base, span),
        Selector::Within { base, ancestor } => {
            validate_contextual_selector(base, span)?;
            validate_contextual_selector(ancestor, span)
        }
        Selector::Before { base, end, .. } => {
            validate_contextual_selector(base, span)?;
            validate_contextual_selector(end, span)
        }
        Selector::After { base, start, .. } => {
            validate_contextual_selector(base, span)?;
            validate_contextual_selector(start, span)
        }
        Selector::Kind(_) | Selector::Label(_) | Selector::Location(_) => Ok(()),
    }
}

pub(in crate::compiler::eval) fn selector_before_after(
    base: crate::entities::selector::Selector,
    method: &str,
    mut args: Args,
) -> SourceResult<crate::entities::selector::Selector> {
    let inclusive = match args.remove_named("inclusive") {
        None => true,
        Some(Value::Bool(value)) => value,
        Some(other) => {
            return Err(found_diags(args.span, &["boolean"], &other));
        }
    };
    if let Some(name) = args.named.keys().next() {
        return Err(vec![unexpected_named_diag(args.span, name)]);
    }
    let [boundary] = args.items.as_slice() else {
        return Err(if args.items.is_empty() {
            missing_arg_diags(args.span, if method == "before" { "end" } else { "start" })
        } else {
            unexpected_arg_diags(args.span)
        });
    };
    let boundary = bindings::value_to_query_selector(boundary).ok_or_else(|| {
        found_diags(args.span, &["label", "function", "location", "selector"], boundary)
    })?;
    validate_contextual_selector(&boundary, args.span)?;
    let selector = if method == "before" {
        crate::entities::selector::Selector::Before {
            base: Box::new(base),
            end: Box::new(boundary),
            inclusive,
        }
    } else {
        crate::entities::selector::Selector::After {
            base: Box::new(base),
            start: Box::new(boundary),
            inclusive,
        }
    };
    Ok(selector)
}

#[cfg(test)]
mod batch_c_contextual_selector_tests {
    use super::*;
    use crate::compiler::stdlib::{native_page, native_table_cell};
    use crate::entities::element_kind::ElementKind;
    use crate::entities::selector::Selector;

    #[test]
    fn v16_c_contextual_selector_preserves_argument_error_precedence() {
        let mut args = Args::positional(vec![Value::Selector(Selector::NativeElement(
            Func::native("cell", native_table_cell),
        ))]);
        args.named.insert("inclusive".into(), Value::Int(1));
        let error =
            selector_before_after(Selector::Kind(ElementKind::Heading), "before", args)
                .unwrap_err();
        assert!(error[0].described().contains("ExpectedFound(boolean, integer)"));
        let ok = selector_before_after(
            Selector::Kind(ElementKind::Heading),
            "after",
            Args::positional(vec![Value::Func(Func::native(
                "alias",
                crate::compiler::stdlib::native_heading,
            ))]),
        )
        .unwrap();
        assert!(matches!(ok, Selector::After { inclusive: true, .. }));
    }

    #[test]
    fn v16_c_contextual_selector_rejects_nonlocatable_boundaries_but_not_base() {
        for method in ["before", "after"] {
            for function in [
                Func::native("cell", native_table_cell),
                Func::native_with_engine("page", native_page),
            ] {
                for value in [
                    Value::Func(function.clone()),
                    Value::Selector(Selector::NativeElement(function.clone())),
                ] {
                    let errors = selector_before_after(
                        Selector::Kind(ElementKind::Heading),
                        method,
                        Args::positional(vec![value]),
                    )
                    .unwrap_err();
                    assert!(errors[0].described().starts_with("NotLocatable"));
                }
            }
            for value in [
                Value::Str("x".into()),
                Value::Selector(Selector::Or(
                    vec![
                        Selector::Kind(ElementKind::Heading),
                        Selector::Regex(crate::entities::regex::Regex::new("x").unwrap()),
                    ]
                    .into(),
                )),
            ] {
                let errors = selector_before_after(
                    Selector::Kind(ElementKind::Heading),
                    method,
                    Args::positional(vec![value]),
                )
                .unwrap_err();
                assert_eq!(errors[0].described(), "TextNotLocatable");
            }
            assert!(selector_before_after(
                Selector::NativeElement(Func::native("cell", native_table_cell)),
                method,
                Args::positional(vec![Value::Selector(Selector::Kind(
                    ElementKind::Heading
                ))])
            )
            .is_ok());
        }
    }
}

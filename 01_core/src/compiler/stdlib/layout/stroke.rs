//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/layout/stroke.md
//! @prompt-hash e2a02980
//! @layer L1
//! @updated 2026-10-08
//!
//! Comportamento de `stdlib/layout::stroke`.

use super::*;

/// What `stroke(dash:)` accepts, in the language's order.
const DASH_ACCEPTED: [&str; 14] = [
    "\"solid\"",
    "\"dotted\"",
    "\"densely-dotted\"",
    "\"loosely-dotted\"",
    "\"dashed\"",
    "\"densely-dashed\"",
    "\"loosely-dashed\"",
    "\"dash-dotted\"",
    "\"densely-dash-dotted\"",
    "\"loosely-dash-dotted\"",
    "array",
    "dictionary",
    "none",
    "auto",
];

/// Componentes em de um tracejado em array ou dicionário, se alguma é não nula.
fn dash_em(value: Option<&Value>) -> Option<crate::entities::geometry::DashPattern> {
    use crate::entities::geometry::{DashLength, DashPattern};
    let (items, phase) = if let Some(Value::Array(items)) = value {
        (items, None)
    } else if let Some(Value::Dict(dict)) = value {
        let Some(Value::Array(items)) = dict.get("array") else { return None };
        (items, dict.get("phase"))
    } else {
        return None;
    };
    let em =
        |value: &Value| if let Value::Length(length) = value { length.em } else { 0.0 };
    let array: Vec<DashLength> = items
        .iter()
        .map(|item| {
            if let Value::Str(_) = item {
                DashLength::LineWidth
            } else {
                DashLength::Length(em(item))
            }
        })
        .collect();
    let phase = phase.map_or(0.0, em);
    let given = phase != 0.0
        || array.iter().any(|entry| {
            *entry != DashLength::Length(0.0) && *entry != DashLength::LineWidth
        });
    given.then_some(DashPattern { array, phase })
}

/// ``expected "a", "b", or auto`` (with ``, found {type}`` when `found` is
/// given): the language's error for a keyword argument of a stroke.
fn choice_error(
    span: Span,
    choices: &[&str],
    found: Option<&Value>,
) -> Vec<SourceDiagnostic> {
    let mut accepted: Vec<String> =
        choices.iter().map(|choice| format!("{choice:?}")).collect();
    accepted.push("auto".into());
    let types = MessageArg::Types(accepted);
    match found {
        None => key_diags(span, MessageKey::Expected, vec![types]),
        Some(value) => key_diags(
            span,
            MessageKey::ExpectedFound,
            vec![
                types,
                MessageArg::Type(
                    crate::compiler::eval::operators::error_formatting::vanilla_type_name(value)
                        .to_string(),
                ),
            ],
        ),
    }
}

pub(crate) fn is_valid_miter_limit(value: f64) -> bool {
    value.is_finite() && value > 0.0
}

fn stroke_paint(
    value: &Value,
    span: Span,
) -> SourceResult<Option<crate::entities::paint::Paint>> {
    use crate::entities::paint::Paint;
    match value {
        Value::Auto => Ok(None),
        Value::Color(color) => Ok(Some(Paint::Solid(color.clone()))),
        Value::Gradient(gradient) => Ok(Some(Paint::Gradient(gradient.clone()))),
        Value::Tiling(tiling) => Ok(Some(Paint::Tiling(tiling.as_ref().clone()))),
        other => Err(found_diags(span, &["color", "gradient", "tiling", "auto"], other)),
    }
}

/// `stroke(positional?, paint: ?, thickness: ?)` → `Value::Stroke` — Passos 227/1499
/// (ADR-0079 PROPOSTO Categoria A.1 Fase 5 Layout candidata).
///
/// Forma: `#stroke(thickness: 2pt)`, `#stroke(paint: red, thickness: 1pt)`
/// ou um único posicional conversível em `Stroke` (ex.: `#stroke(2pt)`).
///
/// **Defaults paridade vanilla**:
/// - `paint: Color/Gradient/Tiling/auto` (named opcional; auto mantém herança).
/// - `thickness: Length` (named opcional; default 1.0 pt).
///
/// **Validações**:
/// - Um posicional não pode ser misturado com named nem com outro posicional.
/// - No caminho named, `thickness > 0` (rejeita 0 e negativos).
/// - Named args restritos aos campos de stroke e à extensão `overhang`.
pub fn native_stroke(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    use crate::entities::geometry::{
        DashLength, DashPattern, LineCap, LineJoin, Stroke, StrokeFields,
    };
    use crate::entities::layout_types::Color;
    use crate::entities::paint::Paint;

    if let Some(value) = args.items.first() {
        if args.items.len() != 1 || !args.named.is_empty() {
            return Err(unexpected_arg_diags(args.span));
        }
        return positional_stroke(value, args.span).map(Value::from);
    }
    let mut given = args.clone();
    given
        .named
        .retain(|key, value| key.as_str() == "overhang" || !matches!(value, Value::Auto));
    let args = &given;

    let paint = args
        .named
        .get("paint")
        .map(|value| stroke_paint(value, args.span))
        .transpose()?
        .flatten();
    let paint_specified = paint.is_some();
    let paint = paint.unwrap_or(Paint::Solid(Color::rgb(0, 0, 0)));

    let thickness = match args.named.get("thickness") {
        Some(val) => extract_length(val)
            .ok_or_else(|| found_length_diags(args.span, &["length", "auto"], val))?,
        None => Length::pt(1.0),
    };

    let parse_name = |field: &str, choices: &[&str]| -> SourceResult<Option<&str>> {
        match args.named.get(field) {
            Some(Value::Str(value)) if choices.contains(&value.as_str()) => {
                Ok(Some(value.as_str()))
            }
            Some(Value::Str(_)) => Err(choice_error(args.span, choices, None)),
            Some(other) => Err(choice_error(args.span, choices, Some(other))),
            None => Ok(None),
        }
    };
    let cap = match parse_name("cap", &["butt", "round", "square"])? {
        Some("round") => LineCap::Round,
        Some("square") => LineCap::Square,
        _ => LineCap::Butt,
    };
    let join = match parse_name("join", &["miter", "round", "bevel"])? {
        Some("round") => LineJoin::Round,
        Some("bevel") => LineJoin::Bevel,
        _ => LineJoin::Miter,
    };
    let miter_limit = match args.named.get("miter-limit") {
        Some(Value::Float(value)) if is_valid_miter_limit(*value) => *value,
        Some(Value::Int(value)) if *value > 0 => *value as f64,
        Some(Value::Float(_) | Value::Int(_)) => {
            return Err(key_diags(args.span, MessageKey::MiterLimitInvalid, vec![]));
        }
        Some(other) => {
            return Err(found_diags(args.span, &["float", "auto"], other));
        }
        None => 4.0,
    };

    fn dash_item(value: &Value) -> Option<DashLength> {
        match value {
            Value::Length(length) if length.abs.to_pt() >= 0.0 => {
                Some(DashLength::Length(length.abs.to_pt()))
            }
            Value::Str(value) if value.as_str() == "dot" => Some(DashLength::LineWidth),
            Value::None
            | Value::Bool(..)
            | Value::Int(..)
            | Value::Float(..)
            | Value::Str(..)
            | Value::Array(..)
            | Value::Dict(..)
            | Value::Module(..)
            | Value::Datetime(..)
            | Value::Func(..)
            | Value::Content(..)
            | Value::LocatedContent(..)
            | Value::Auto
            | Value::Length(..)
            | Value::Relative(..)
            | Value::Ratio(..)
            | Value::Angle(..)
            | Value::Color(..)
            | Value::Stroke(..)
            | Value::Fraction(..)
            | Value::Align(..)
            | Value::Location(..)
            | Value::Gradient(..)
            | Value::Regex(..)
            | Value::Tiling(..)
            | Value::Bytes(..)
            | Value::Decimal(..)
            | Value::Duration(..)
            | Value::Version(..)
            | Value::Selector(..)
            | Value::Symbol(..)
            | Value::Args(..)
            | Value::State(..)
            | Value::Counter(..)
            | Value::Label(..)
            | Value::Dir(..)
            | Value::Path(..)
            | Value::Type(..)
            | Value::SpotColorant(..) => None,
        }
    }
    fn dash_array(values: &[Value]) -> Option<Vec<DashLength>> {
        (!values.is_empty())
            .then(|| values.iter().map(dash_item).collect::<Option<Vec<_>>>())?
    }
    fn preset(name: &str) -> Option<Vec<DashLength>> {
        let l = DashLength::LineWidth;
        let pt = |value| DashLength::Length(value);
        Some(match name {
            "dotted" => vec![l, pt(2.0)],
            "densely-dotted" => vec![l, pt(1.0)],
            "loosely-dotted" => vec![l, pt(4.0)],
            "dashed" => vec![pt(3.0), pt(3.0)],
            "densely-dashed" => vec![pt(3.0), pt(2.0)],
            "loosely-dashed" => vec![pt(3.0), pt(6.0)],
            "dash-dotted" => vec![pt(3.0), pt(2.0), l, pt(2.0)],
            "densely-dash-dotted" => vec![pt(3.0), pt(1.0), l, pt(1.0)],
            "loosely-dash-dotted" => vec![pt(3.0), pt(4.0), l, pt(4.0)],
            _ => return None,
        })
    }
    let dash = match args.named.get("dash") {
        None | Some(Value::None) => None,
        Some(Value::Str(name)) => {
            preset(name.as_str()).map(|array| DashPattern { array, phase: 0.0 })
        }
        Some(Value::Array(values)) => {
            dash_array(values).map(|array| DashPattern { array, phase: 0.0 })
        }
        Some(Value::Dict(dict)) => {
            let array = match dict.get("array") {
                Some(Value::Array(values)) => dash_array(values),
                _ => None,
            };
            let phase = match dict.get("phase") {
                None => Some(0.0),
                Some(Value::Length(value)) => Some(value.abs.to_pt()),
                _ => None,
            };
            array.zip(phase).map(|(array, phase)| DashPattern { array, phase })
        }
        _ => None,
    };
    if args.named.contains_key("dash")
        && dash.is_none()
        && !matches!(args.named.get("dash"), Some(Value::None))
    {
        return Err(match args.named.get("dash") {
            Some(Value::Str(_)) => vec![expected_diag(args.span, &DASH_ACCEPTED)],
            Some(Value::Array(values)) => match values
                .iter()
                .find(|item| dash_item(item).is_none())
            {
                Some(item) if !matches!(item, Value::Length(_)) => {
                    found_length_diags(args.span, &["\"dot\"", "length"], item)
                }
                _ => {
                    found_diags(args.span, &DASH_ACCEPTED, &Value::Array(values.clone()))
                }
            },
            Some(other) => found_diags(args.span, &DASH_ACCEPTED, other),
            None => unexpected_arg_diags(args.span),
        });
    }

    // P252 — overhang opcional; default vanilla `true` quando ausente.
    let overhang = match args.named.get("overhang") {
        Some(Value::Bool(b)) => *b,
        Some(other) => return Err(found_diags(args.span, &["boolean"], other)),
        None => true,
    };

    for key in args.named.keys() {
        if !["paint", "thickness", "cap", "join", "dash", "miter-limit", "overhang"]
            .contains(&key.as_str())
        {
            return Err(unexpected_named_diags(args.span, key));
        }
    }

    Ok(Value::from(Stroke {
        paint,
        thickness,
        cap,
        join,
        dash,
        dash_em: dash_em(args.named.get("dash")),
        miter_limit,
        specified: StrokeFields {
            paint: paint_specified,
            thickness: args.named.contains_key("thickness"),
            cap: args.named.contains_key("cap"),
            join: args.named.contains_key("join"),
            dash: args.named.contains_key("dash"),
            miter_limit: args.named.contains_key("miter-limit"),
        },
        overhang,
    }))
}

/// P1499 — conversão do único argumento posicional de stroke().
///
/// Diferentemente do caminho named legado, conserva os slots automáticos
/// da linguagem, aceita espessuras não positivas e valida a forma Dict
/// conforme a conversão Stroke do vanilla. O render decide separadamente
/// como tratar esses comprimentos.
pub(crate) fn positional_stroke(
    value: &Value,
    span: Span,
) -> SourceResult<crate::entities::geometry::Stroke> {
    use crate::entities::geometry::{DashLength, DashPattern, LineCap, LineJoin, Stroke};
    use crate::entities::paint::Paint;

    fn invalid(span: Span, field: &str, value: &Value) -> Vec<SourceDiagnostic> {
        let accepted: Vec<&str> = match field {
            "dash" if matches!(value, Value::Str(_)) => {
                return vec![expected_diag(span, &DASH_ACCEPTED)]
            }
            "dash" if matches!(value, Value::Length(_)) => DASH_ACCEPTED.to_vec(),
            "dash" => vec!["\"dot\"", "length"],
            "dash.array" => vec!["array"],
            "dash.phase" => vec!["length"],
            "thickness" => vec!["length", "auto"],
            "cap" => {
                return choice_error(span, &["butt", "round", "square"], Some(value))
            }
            "join" => {
                return choice_error(span, &["miter", "round", "bevel"], Some(value))
            }
            _ => vec!["float", "auto"],
        };
        found_length_diags(span, &accepted, value)
    }

    fn dash_item(value: &Value, span: Span) -> SourceResult<DashLength> {
        match value {
            Value::Length(length) => Ok(DashLength::Length(length.abs.to_pt())),
            Value::Str(name) if name.as_str() == "dot" => Ok(DashLength::LineWidth),
            other => Err(invalid(span, "dash", other)),
        }
    }

    fn dash_array(values: &[Value], span: Span) -> SourceResult<Vec<DashLength>> {
        values.iter().map(|item| dash_item(item, span)).collect()
    }

    fn dash_preset(name: &str) -> Option<Vec<DashLength>> {
        let l = DashLength::LineWidth;
        let pt = DashLength::Length;
        Some(match name {
            "solid" => vec![],
            "dotted" => vec![l, pt(2.0)],
            "densely-dotted" => vec![l, pt(1.0)],
            "loosely-dotted" => vec![l, pt(4.0)],
            "dashed" => vec![pt(3.0), pt(3.0)],
            "densely-dashed" => vec![pt(3.0), pt(2.0)],
            "loosely-dashed" => vec![pt(3.0), pt(6.0)],
            "dash-dotted" => vec![pt(3.0), pt(2.0), l, pt(2.0)],
            "densely-dash-dotted" => vec![pt(3.0), pt(1.0), l, pt(1.0)],
            "loosely-dash-dotted" => vec![pt(3.0), pt(4.0), l, pt(4.0)],
            _ => return None,
        })
    }

    fn dash(value: &Value, span: Span) -> SourceResult<Option<DashPattern>> {
        let pattern = match value {
            Value::None => return Ok(None),
            Value::Str(name) => DashPattern {
                array: dash_preset(name.as_str())
                    .ok_or_else(|| invalid(span, "dash", value))?,
                phase: 0.0,
            },
            Value::Array(values) => {
                DashPattern { array: dash_array(values, span)?, phase: 0.0 }
            }
            Value::Dict(dict) => {
                for key in dict.keys() {
                    if !["array", "phase"].contains(&key.as_str()) {
                        return Err(vec![unexpected_key_diag(
                            span,
                            key,
                            &["array", "phase"],
                        )]);
                    }
                }
                let array = match dict.get("array") {
                    Some(Value::Array(values)) => dash_array(values, span)?,
                    Some(other) => return Err(invalid(span, "dash.array", other)),
                    None => {
                        return Err(key_diags(
                            span,
                            MessageKey::DictMissingKey,
                            vec![MessageArg::Repr("\"array\"".into())],
                        ));
                    }
                };
                let phase = match dict.get("phase") {
                    Some(Value::Length(length)) => length.abs.to_pt(),
                    Some(other) => return Err(invalid(span, "dash.phase", other)),
                    None => 0.0,
                };
                DashPattern { array, phase }
            }
            other => return Err(invalid(span, "dash", other)),
        };
        Ok(Some(pattern))
    }

    if let Value::Stroke(stroke) = value {
        return Ok(stroke.as_ref().clone());
    }

    let mut stroke = Stroke { overhang: true, ..Stroke::default() };
    match value {
        Value::Length(length) => {
            stroke.thickness = *length;
            stroke.specified.thickness = true;
        }
        Value::Color(color) => {
            stroke.paint = Paint::Solid(color.clone());
            stroke.specified.paint = true;
        }
        Value::Gradient(gradient) => {
            stroke.paint = Paint::Gradient(gradient.clone());
            stroke.specified.paint = true;
        }
        Value::Tiling(tiling) => {
            stroke.paint = Paint::Tiling(tiling.as_ref().clone());
            stroke.specified.paint = true;
        }
        Value::Dict(dict) => {
            for key in dict.keys() {
                if !["paint", "thickness", "cap", "join", "dash", "miter-limit"]
                    .contains(&key.as_str())
                {
                    return Err(vec![unexpected_key_diag(
                        span,
                        key,
                        &["paint", "thickness", "cap", "join", "dash", "miter-limit"],
                    )]);
                }
            }
            if let Some(paint) = dict
                .get("paint")
                .map(|value| stroke_paint(value, span))
                .transpose()?
                .flatten()
            {
                stroke.paint = paint;
                stroke.specified.paint = true;
            }
            match dict.get("thickness") {
                None | Some(Value::Auto) => {}
                Some(Value::Length(length)) => {
                    stroke.thickness = *length;
                    stroke.specified.thickness = true;
                }
                Some(other) => return Err(invalid(span, "thickness", other)),
            }
            match dict.get("cap") {
                None | Some(Value::Auto) => {}
                Some(Value::Str(name)) => {
                    stroke.cap = match name.as_str() {
                        "butt" => LineCap::Butt,
                        "round" => LineCap::Round,
                        "square" => LineCap::Square,
                        _ => {
                            return Err(choice_error(
                                span,
                                &["butt", "round", "square"],
                                None,
                            ))
                        }
                    };
                    stroke.specified.cap = true;
                }
                Some(other) => return Err(invalid(span, "cap", other)),
            }
            match dict.get("join") {
                None | Some(Value::Auto) => {}
                Some(Value::Str(name)) => {
                    stroke.join = match name.as_str() {
                        "miter" => LineJoin::Miter,
                        "round" => LineJoin::Round,
                        "bevel" => LineJoin::Bevel,
                        _ => {
                            return Err(choice_error(
                                span,
                                &["miter", "round", "bevel"],
                                None,
                            ))
                        }
                    };
                    stroke.specified.join = true;
                }
                Some(other) => return Err(invalid(span, "join", other)),
            }
            match dict.get("dash") {
                None | Some(Value::Auto) => {}
                Some(value) => {
                    stroke.dash = dash(value, span)?;
                    stroke.dash_em = dash_em(Some(value));
                    stroke.specified.dash = true;
                }
            }
            match dict.get("miter-limit") {
                None | Some(Value::Auto) => {}
                Some(Value::Float(limit)) => {
                    stroke.miter_limit = *limit;
                    stroke.specified.miter_limit = true;
                }
                Some(Value::Int(limit)) => {
                    stroke.miter_limit = *limit as f64;
                    stroke.specified.miter_limit = true;
                }
                Some(other) => return Err(invalid(span, "miter-limit", other)),
            }
        }
        other => {
            return Err(found_length_diags(
                span,
                &["length", "color", "gradient", "tiling", "dictionary", "stroke"],
                other,
            ));
        }
    }
    Ok(stroke)
}

#[cfg(test)]
mod batch_f_dash_tests {
    use super::*;
    use crate::contracts::world::World;
    use crate::entities::font_book::FontBook;
    use crate::entities::source::Source;
    use crate::entities::world_types::{
        Bytes, Datetime, FileError, FileResult, Font, Library,
    };
    #[derive(Default)]
    struct NoIoWorld {
        library: Library,
        book: FontBook,
    }
    impl World for NoIoWorld {
        fn library(&self) -> &Library {
            &self.library
        }
        fn book(&self) -> &FontBook {
            &self.book
        }
        fn main(&self) -> FileId {
            FileId::from_raw(std::num::NonZeroU16::new(74).unwrap())
        }
        fn source(&self, _: FileId) -> FileResult<Source> {
            Err(FileError::NotFound(Default::default()))
        }
        fn file(&self, _: FileId) -> FileResult<Bytes> {
            Err(FileError::NotFound(Default::default()))
        }
        fn font(&self, _: usize) -> Option<Font> {
            None
        }
        fn today(
            &self,
            _: Option<crate::entities::duration::Duration>,
        ) -> Option<Datetime> {
            None
        }
    }
    fn call(dash: Value) -> SourceResult<Value> {
        let world = NoIoWorld::default();
        let mut args = Args::positional(vec![]);
        args.span = Span::from_range(world.main(), 3..8);
        args.named.insert("dash".into(), dash);
        native_stroke(&mut EvalContext::new(), &args, &world, world.main())
    }
    #[test]
    fn batch_f_dash_native_keeps_order_dot_and_dictionary_phase() {
        use crate::entities::geometry::DashLength;
        let array = vec![
            Value::Length(Length::pt(2.0)),
            Value::Str("dot".into()),
            Value::Length(Length::pt(0.0)),
        ];
        let Value::Stroke(stroke) = call(Value::Array(array.clone())).unwrap() else {
            panic!("stroke")
        };
        let dash = stroke.dash.as_ref().unwrap();
        assert_eq!(
            dash.array,
            vec![DashLength::Length(2.0), DashLength::LineWidth, DashLength::Length(0.0)]
        );
        assert_eq!(dash.phase, 0.0);
        let dict = [
            ("array".into(), Value::Array(array)),
            ("phase".into(), Value::Length(Length::pt(3.0))),
        ]
        .into_iter()
        .collect();
        let Value::Stroke(stroke) = call(Value::Dict(dict)).unwrap() else {
            panic!("stroke")
        };
        assert_eq!(stroke.dash.as_ref().unwrap().phase, 3.0);
    }
    #[test]
    fn batch_f_dash_native_preserves_guard_rejection_and_current_length_debt() {
        for values in [
            vec![],
            vec![Value::Length(Length::pt(-1.0))],
            vec![Value::Length(Length::pt(f64::NAN))],
            vec![Value::Str("dash".into())],
            vec![Value::Int(1)],
            vec![Value::Length(Length::pt(1.0)), Value::Bool(false)],
        ] {
            let errors = call(Value::Array(values)).unwrap_err();
            assert_eq!(errors.len(), 1);
            assert!(
                crate::entities::source_result::described(&errors[0])
                    .starts_with("ExpectedFound("),
                "{:?}",
                errors[0]
            );
            assert_eq!(
                errors[0].span,
                Span::from_range(NoIoWorld::default().main(), 3..8)
            );
        }
        for (length, expected) in
            [(Length::em(2.0), 0.0), (Length::pt(f64::INFINITY), f64::INFINITY)]
        {
            let Value::Stroke(stroke) =
                call(Value::Array(vec![Value::Length(length)])).unwrap()
            else {
                panic!("stroke")
            };
            assert_eq!(
                stroke.dash.as_ref().unwrap().array,
                vec![crate::entities::geometry::DashLength::Length(expected)]
            );
        }
    }

    #[test]
    fn named_auto_fields_stay_unspecified_and_zero_thickness_is_accepted() {
        let world = NoIoWorld::default();
        let mut args = Args::positional(vec![]);
        args.named.insert("cap".into(), Value::Str("round".into()));
        args.named.insert("thickness".into(), Value::Auto);
        let Value::Stroke(stroke) =
            native_stroke(&mut EvalContext::new(), &args, &world, world.main()).unwrap()
        else {
            panic!("stroke")
        };
        assert!(!stroke.specified.thickness);
        assert!(stroke.specified.cap);
        let mut args = Args::positional(vec![]);
        args.named.insert("thickness".into(), Value::Length(Length::pt(0.0)));
        assert!(
            native_stroke(&mut EvalContext::new(), &args, &world, world.main()).is_ok()
        );
    }
}

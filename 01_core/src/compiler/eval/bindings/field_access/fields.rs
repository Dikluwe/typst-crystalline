//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/eval/bindings/field_access/fields.md
//! @prompt-hash 08a16810
//! @layer L1
//! @updated 2026-10-07

use super::*;

/// Feature that gates `field` on `target`, when it is not enabled.
///
/// Field access and `import` share these gates: `std.asset`, `std.html`,
/// `format.html`, `format.bundle` and the accessibility fields of `pdf`.
pub(in crate::compiler::eval) fn module_field_gate(
    target: &Value,
    field: &str,
    features: crate::entities::compiler_features::Features,
) -> Option<&'static str> {
    use crate::entities::compiler_features::Feature;
    let (feature, name) = match field {
        // P1484 — gate apenas no std efetivo; módulos e dicts homônimos não são gated.
        "asset" if matches!(target, Value::Module(module) if is_effective_std_module(module)) => {
            (Feature::Bundle, "bundle")
        }
        // `std.html` e `format.html` existem internamente em todos os perfis, mas
        // o acesso público é feature-gated.
        "html" if matches!(target, Value::Module(module) if is_effective_std_module(module) || is_effective_format_module(module)) => {
            (Feature::Html, "html")
        }
        "bundle" if matches!(target, Value::Module(module) if is_effective_format_module(module)) => {
            (Feature::Bundle, "bundle")
        }
        // P1464 — o módulo global e a função format.pdf partilham o gate a11y-extras.
        "table-summary" | "header-cell" | "data-cell" if is_a11y_pdf_target(target) => {
            (Feature::A11yExtras, "a11y-extras")
        }
        _ => return None,
    };
    (!features.contains(feature)).then_some(name)
}

pub(in crate::compiler::eval) fn check_module_field_feature(
    target: &Value,
    field: &str,
    span: Span,
    features: crate::entities::compiler_features::Features,
) -> SourceResult<()> {
    // A checagem ocorre antes do lookup e, portanto, antes de qualquer
    // avaliação dos argumentos de uma set rule. O gate a11y-extras é checado
    // depois do despacho de coleções, em `eval_field_access_with_target`.
    match module_field_gate(target, field, features) {
        Some(feature) if feature != "a11y-extras" => {
            Err(vec![feature_not_enabled(span, field, feature)])
        }
        _ => Ok(()),
    }
}

/// ``cannot access field `{field}` because the `{feature}` feature is not
/// enabled``, with the vanilla's two hints.
fn feature_not_enabled(span: Span, field: &str, feature: &str) -> SourceDiagnostic {
    key_diag(
        span,
        MessageKey::FieldFeatureNotEnabled,
        vec![MessageArg::Name(field.to_string()), MessageArg::Name(feature.to_string())],
    )
    .with_hint(Message::new(
        MessageKey::TryEnablingFeature,
        vec![MessageArg::Name(feature.to_string())],
    ))
    .with_hint(Message::new(MessageKey::SeeCompilerFeatures, vec![]))
}

/// The scope that `import` reads from a value.
pub(in crate::compiler::eval) enum ValueScope<'a> {
    /// The bindings of a module.
    Module(&'a crate::entities::module::Module),
    /// The namespace of a native function, empty when it has none.
    Func(Option<&'a crate::entities::scope::Scope>),
    /// The language scope of a type.
    Type(Type),
}

/// Why a value has no scope to import from.
pub(in crate::compiler::eval) enum NoScope {
    /// A user closure, or a `with` of one.
    UserFunction,
    /// Any value that is not a module, function or type.
    NotScoped,
}

/// The scope of `value`, as `import` reads it.
pub(in crate::compiler::eval) fn value_scope(
    value: &Value,
) -> Result<ValueScope<'_>, NoScope> {
    match value {
        Value::Module(module) => Ok(ValueScope::Module(module)),
        Value::Func(func) if is_user_defined_closure(func) => Err(NoScope::UserFunction),
        Value::Func(func) => Ok(ValueScope::Func(func.namespace())),
        Value::Type(ty) => Ok(ValueScope::Type(*ty)),
        _ => Err(NoScope::NotScoped),
    }
}

impl ValueScope<'_> {
    /// The member `name` of the scope.
    pub(in crate::compiler::eval) fn get(&self, name: &str) -> Option<Value> {
        match self {
            Self::Module(module) => module.scope().get(name).cloned(),
            Self::Func(namespace) => namespace.and_then(|scope| scope.get(name)).cloned(),
            Self::Type(ty) => type_scope_names(*ty)
                .contains(&name)
                .then(|| {
                    eval_value_field_access(Value::Type(*ty), name, Span::detached()).ok()
                })
                .flatten(),
        }
    }

    /// Every member of the scope, in scope order.
    pub(in crate::compiler::eval) fn members(&self) -> Vec<(String, Value)> {
        match self {
            Self::Module(module) => module
                .scope()
                .iter()
                .map(|(name, binding)| (name.to_string(), binding.value().clone()))
                .collect(),
            Self::Func(namespace) => namespace
                .map(|scope| {
                    scope
                        .iter()
                        .map(|(name, binding)| {
                            (name.to_string(), binding.value().clone())
                        })
                        .collect()
                })
                .unwrap_or_default(),
            Self::Type(ty) => type_scope_names(*ty)
                .iter()
                .filter_map(|name| self.get(name).map(|value| (name.to_string(), value)))
                .collect(),
        }
    }
}

/// Members of each type's language scope, measured against the pinned vanilla
/// (`00_nucleo/diagnostics/import-sources-package-2026-11-30.pt-BR.md`). Each
/// name resolves through the type field access below.
fn type_scope_names(ty: Type) -> &'static [&'static str] {
    match ty {
        Type::Int => &[
            "bit-and",
            "bit-lshift",
            "bit-not",
            "bit-or",
            "bit-rshift",
            "bit-xor",
            "from-bytes",
            "max",
            "min",
            "signum",
            "to-bytes",
        ],
        Type::Float => {
            &["from-bytes", "inf", "is-infinite", "is-nan", "nan", "signum", "to-bytes"]
        }
        Type::Str => &[
            "at",
            "clusters",
            "codepoints",
            "contains",
            "ends-with",
            "find",
            "first",
            "from-unicode",
            "last",
            "len",
            "match",
            "matches",
            "normalize",
            "position",
            "replace",
            "rev",
            "slice",
            "split",
            "starts-with",
            "to-unicode",
            "trim",
        ],
        Type::Array => &[
            "all",
            "any",
            "at",
            "chunks",
            "contains",
            "dedup",
            "enumerate",
            "filter",
            "find",
            "first",
            "flatten",
            "fold",
            "insert",
            "intersperse",
            "join",
            "last",
            "len",
            "map",
            "pop",
            "position",
            "product",
            "push",
            "range",
            "reduce",
            "remove",
            "rev",
            "slice",
            "sorted",
            "split",
            "sum",
            "to-dict",
            "windows",
            "zip",
        ],
        Type::Dictionary => {
            &["at", "filter", "insert", "keys", "len", "map", "pairs", "remove", "values"]
        }
        Type::Datetime => &[
            "day", "display", "hour", "minute", "month", "ordinal", "second", "today",
            "weekday", "year",
        ],
        Type::Function => &["where", "with"],
        Type::Content => &["at", "fields", "func", "has", "location"],
        Type::Length => &["cm", "inches", "mm", "pt", "to-absolute"],
        Type::Angle => &["deg", "rad"],
        Type::Color => &[
            "aqua",
            "black",
            "blue",
            "cmyk",
            "components",
            "darken",
            "desaturate",
            "eastern",
            "fuchsia",
            "gray",
            "green",
            "hsl",
            "hsv",
            "lighten",
            "lime",
            "linear-rgb",
            "luma",
            "map",
            "maroon",
            "mix",
            "navy",
            "negate",
            "oklab",
            "oklch",
            "olive",
            "opacify",
            "orange",
            "purple",
            "red",
            "rgb",
            "rotate",
            "saturate",
            "silver",
            "space",
            "teal",
            "to-hex",
            "transparentize",
            "white",
            "yellow",
        ],
        Type::Alignment => &[
            "axis", "bottom", "center", "end", "horizon", "inv", "left", "right",
            "start", "top",
        ],
        Type::Location => &["page", "page-numbering", "position"],
        Type::Gradient => &[
            "angle",
            "center",
            "conic",
            "focal-center",
            "focal-radius",
            "kind",
            "linear",
            "radial",
            "radius",
            "relative",
            "repeat",
            "sample",
            "samples",
            "sharp",
            "space",
            "stops",
        ],
        Type::Bytes => &["at", "len", "slice"],
        Type::Duration => &["days", "hours", "minutes", "seconds", "weeks"],
        Type::Version => &["at"],
        Type::Selector => &["after", "and", "before", "or", "within"],
        Type::Arguments => &["at", "filter", "len", "map", "named", "pos"],
        Type::State => &["at", "final", "get", "update"],
        Type::Counter => &["at", "display", "final", "get", "step", "update"],
        Type::Direction => &[
            "axis", "btt", "end", "from", "inv", "ltr", "rtl", "sign", "start", "to",
            "ttb",
        ],
        Type::None
        | Type::Auto
        | Type::Bool
        | Type::Module
        | Type::Ratio
        | Type::Relative
        | Type::Stroke
        | Type::Fraction
        | Type::Regex
        | Type::Tiling
        | Type::Decimal
        | Type::Symbol
        | Type::Label
        | Type::Path
        | Type::Type => &[],
        Type::SpotColorant => &["tint"],
    }
}

pub(in crate::compiler::eval) fn eval_field_access(
    access: crate::entities::ast::expr::FieldAccess<'_>,
    scopes: &mut Scopes<'_>,
    ctx: &mut EvalContext,
    engine: &mut Engine<'_>,
) -> SourceResult<Value> {
    let target = eval_expr(access.target(), scopes, ctx, engine)?;
    eval_field_access_with_target(access, target, scopes, ctx, engine)
}

pub(in crate::compiler::eval) fn eval_field_access_with_target(
    access: crate::entities::ast::expr::FieldAccess<'_>,
    target: Value,
    scopes: &mut Scopes<'_>,
    ctx: &mut EvalContext,
    engine: &mut Engine<'_>,
) -> SourceResult<Value> {
    use crate::entities::ast::AstNode;
    let field = access.field().as_str();

    check_module_field_feature(&target, field, access.field().span(), ctx.features)?;

    // P509 — field access em coleções despacha para métodos de instância.
    if let Some(result) = crate::compiler::stdlib::try_dispatch_collection_method(
        target.clone(),
        field,
        crate::entities::args::Args::positional(vec![]),
        None,
        scopes,
        ctx,
        engine,
    ) {
        return result;
    }

    if let Value::Func(f) = &target {
        if let Some(call) = f.native_fn_addr() {
            use crate::compiler::stdlib::{
                native_move, native_rotate, native_scale, native_skew,
            };
            let family = [
                (native_move as fn(_, _, _, _) -> _, "move"),
                (native_rotate as fn(_, _, _, _) -> _, "rotate"),
                (native_scale as fn(_, _, _, _) -> _, "scale"),
                (native_skew as fn(_, _, _, _) -> _, "skew"),
            ]
            .into_iter()
            .find(|(candidate, _)| std::ptr::fn_addr_eq(call, *candidate));
            if let Some((_, name)) = family {
                use crate::entities::layout_types::{
                    Align2D, Angle, HAlign, Length, Ratio, VAlign,
                };
                let default = match (name, field) {
                    ("move", "dx" | "dy") => {
                        Some(Value::Relative(crate::entities::rel::Rel {
                            rel: 0.0,
                            abs: Length::ZERO,
                        }))
                    }
                    ("rotate", "angle") | ("skew", "ax" | "ay") => {
                        Some(Value::Angle(Angle::deg(0.0)))
                    }
                    ("scale", "x" | "y") => Some(Value::Ratio(Ratio(1.0))),
                    ("rotate" | "scale" | "skew", "origin") => {
                        Some(Value::Align(Align2D {
                            h: Some(HAlign::Center),
                            v: Some(VAlign::Horizon),
                        }))
                    }
                    ("rotate" | "scale" | "skew", "reflow") => Some(Value::Bool(false)),
                    _ => None,
                };
                if let Some(default) = default {
                    if !ctx.styles_known() {
                        return Err(vec![key_diag(
                            access.span(),
                            MessageKey::ContextRequired,
                            vec![],
                        )
                        .with_hint(Message::new(
                            MessageKey::TryWrappingInContext,
                            vec![],
                        ))]);
                    }
                    let value = engine.styles.custom(&format!("{name}.{field}")).cloned();
                    return Ok(match (value, default) {
                        (Some(Value::Align(a)), Value::Align(d)) => {
                            Value::Align(Align2D { h: a.h.or(d.h), v: a.v.or(d.v) })
                        }
                        (Some(value), _) => value,
                        (None, default) => default,
                    });
                }
            }
        }
    }

    // P792 — `text.<campo>`: quando o target é Value::Func("text") e o field é
    // um parâmetro de estilo, ler da StyleChain activa.
    if let Value::Func(ref f) = target {
        if f.name() == Some("text") {
            if matches!(field, "size" | "lang") && !ctx.styles_known() {
                return Err(context_unknown(access.field().span()));
            }
            match field {
                "size" => {
                    return Ok(Value::Length(crate::entities::layout_types::Length::pt(
                        engine.styles.size(),
                    )));
                }
                "lang" => {
                    let lang =
                        match (engine.styles.lang(), engine.styles.custom("text.lang")) {
                            (Some(lang), _) => lang.as_str().into(),
                            (None, Some(Value::Str(s))) => s.clone(),
                            _ => "en".into(),
                        };
                    return Ok(Value::Str(lang));
                }
                _ => {} // cai no eval_value_field_access normal
            }
        }
    }

    // A settable field of an element function reads the active styles.
    if let Some(element) = get_rule_element(&target, field) {
        if !ctx.styles_known() {
            return Err(context_unknown(access.field().span()));
        }
        let read =
            crate::compiler::eval::rules::set_schema::get(element, field, ctx, engine);
        if let Some(result) = read {
            return result;
        }
    }

    // P1464 — o módulo global e a função format.pdf partilham o gate
    // a11y-extras. A função é reconhecida por identidade nativa e namespace,
    // inclusive através de aplicação parcial.
    if is_a11y_pdf_target(&target)
        && matches!(field, "table-summary" | "header-cell" | "data-cell")
        && !ctx
            .features
            .contains(crate::entities::compiler_features::Feature::A11yExtras)
    {
        return Err(vec![feature_not_enabled(
            access.field().span(),
            field,
            "a11y-extras",
        )]);
    }

    // Guardar só a identidade Arc do módulo, para consultar metadata
    // depois de um lookup válido sem clonar os demais tipos de Value.
    let warning_module = match &target {
        Value::Module(module) => Some(module.clone()),
        _ => None,
    };

    let span = if matches!(
        &target,
        Value::Module(_)
            | Value::Type(_)
            | Value::Dict(_)
            | Value::Content(_)
            | Value::Float(_)
            | Value::Int(_)
            | Value::Str(_)
            | Value::Bool(_)
            | Value::None
            | Value::Auto
            | Value::Array(_)
    ) || matches!(&target, Value::Func(f) if native_public_name(f).is_some() || is_user_defined_closure(f))
    {
        access.field().span()
    } else {
        access.span()
    };
    let value = eval_value_field_access(target, field, span)?;
    if let Some(module) = warning_module {
        warn_deprecated_symbol_binding(
            scopes,
            &module,
            field,
            &value,
            access.field().span(),
            engine,
        );
    }
    Ok(value)
}

pub(in crate::compiler::eval) fn eval_value_field_access(
    target: Value,
    field: &str,
    span: Span,
) -> SourceResult<Value> {
    match target {
        Value::Dict(d) => d.get(field).cloned().ok_or_else(|| {
            key_diags(
                span,
                MessageKey::DictMissingKey,
                vec![MessageArg::Repr(format!("{field:?}"))],
            )
        }),
        // Field access em elementos estruturados — usado por show rules (Passo 68).
        Value::LocatedContent(c, _) => {
            let value = match c.fields() {
                Some(fields) => fields.get(field).cloned(),
                None => {
                    if labelled_content(c.content()).is_some() {
                        return eval_value_field_access(
                            Value::Content(c.into_content()),
                            field,
                            span,
                        );
                    }
                    if is_presence_content(c.content())
                        || is_matrix_or_cell_content(c.content())
                    {
                        return declared_content_field_access(c.content(), field, span);
                    }
                    c.content().get_field(field)
                }
            };
            if value.is_none()
                && (is_presence_content(c.content())
                    || is_matrix_or_cell_content(c.content()))
                && matches!(
                    content_field(c.content(), field),
                    ContentField::Set(_) | ContentField::Unset
                )
            {
                return Err(field_not_known(span, field, c.content().elem_name()));
            }
            value.ok_or_else(|| element_no_field(span, c.content().elem_name(), field))
        }
        Value::Content(c) if labelled_content(&c).is_some() => {
            let Some(labelled) = labelled_content(&c) else {
                unreachable!("guarded by labelled_content")
            };
            if field == "label" {
                Ok(Value::Label(crate::entities::label::Label(labelled.name.to_string())))
            } else {
                eval_value_field_access(
                    Value::Content(labelled.body.clone()),
                    field,
                    span,
                )
            }
        }
        Value::Content(c) => {
            if is_presence_content(&c) || is_matrix_or_cell_content(&c) {
                declared_content_field_access(&c, field, span)
            } else {
                c.get_field(field)
                    .ok_or_else(|| element_no_field(span, c.elem_name(), field))
            }
        }
        // P785b — Field access em Value::Relative (RelativeLength / Rel)
        Value::Relative(rel) => match field {
            "ratio" => Ok(Value::Ratio(crate::entities::layout_types::Ratio(rel.rel))),
            "length" => Ok(Value::Length(rel.abs)),
            _ => Err(value_no_field(span, "relative length", field)),
        },
        // P785b — Field access em Value::Align (Alignment)
        Value::Align(align) => match field {
            "x" => Ok(align
                .h
                .map(|h| {
                    Value::Align(crate::entities::layout_types::Align2D {
                        h: Some(h),
                        v: None,
                    })
                })
                .unwrap_or(Value::None)),
            "y" => Ok(align
                .v
                .map(|v| {
                    Value::Align(crate::entities::layout_types::Align2D {
                        h: None,
                        v: Some(v),
                    })
                })
                .unwrap_or(Value::None)),
            _ => Err(value_no_field(span, "alignment", field)),
        },
        // P785b — Field access em Value::Length
        Value::Length(len) => match field {
            "em" => Ok(Value::Float(len.em)),
            "abs" => Ok(Value::Length(crate::entities::layout_types::Length::pt(
                len.abs.to_pt(),
            ))),
            _ => Err(value_no_field(span, "length", field)),
        },
        // P785b — Field access em Value::Stroke
        Value::Stroke(stroke) => stroke_field(&stroke, field)
            .ok_or_else(|| value_no_field(span, "stroke", field)),
        // P684 — Field access em Value::Version
        Value::Version(v) => match field {
            "major" => Ok(Value::Int(v.component(0) as i64)),
            "minor" => Ok(Value::Int(v.component(1) as i64)),
            "patch" => Ok(Value::Int(v.component(2) as i64)),
            _ => Err(value_no_field(span, "version", field)),
        },
        // P412 — Field access em Value::Duration
        Value::Duration(d) => {
            const NANOS_PER_SECOND: f64 = 1_000_000_000.0;
            const NANOS_PER_MINUTE: f64 = 60_000_000_000.0;
            const NANOS_PER_HOUR: f64 = 3_600_000_000_000.0;
            const NANOS_PER_DAY: f64 = 86_400_000_000_000.0;
            match field {
                "seconds" => Ok(Value::Float(d.nanos as f64 / NANOS_PER_SECOND)),
                "minutes" => Ok(Value::Float(d.nanos as f64 / NANOS_PER_MINUTE)),
                "hours" => Ok(Value::Float(d.nanos as f64 / NANOS_PER_HOUR)),
                "days" => Ok(Value::Float(d.nanos as f64 / NANOS_PER_DAY)),
                _ => Err(value_no_field(span, "duration", field)),
            }
        }
        // P493a — Field access em Value::Array
        Value::Array(arr) => match field {
            "len" => Ok(Value::Int(arr.len() as i64)),
            "first" => Ok(arr.first().cloned().unwrap_or(Value::None)),
            "last" => Ok(arr.last().cloned().unwrap_or(Value::None)),
            _ => Err(no_fields_on(span, "array")),
        },
        // P504 — Field access em Value::Args
        Value::Args(a) => match field {
            _ if a.named.contains_key(field) => Ok(a.named[field].clone()),
            "named" => Ok(Value::Dict(a.named.clone())),
            "positional" => Ok(Value::Array(a.items.clone())),
            _ => Err(value_no_field(span, "arguments", field)),
        },
        // P493b — Field access em Value::Func com namespace
        Value::Func(f) => match f.namespace().and_then(|ns| ns.get(field)) {
            Some(value) => Ok(value.clone()),
            None => Err(match native_public_name(&f) {
                Some(name) => key_diags(
                    span,
                    MessageKey::FunctionNoField,
                    vec![
                        MessageArg::Name(name.to_string()),
                        MessageArg::Name(field.to_string()),
                    ],
                ),
                None if is_user_defined_closure(&f) => {
                    key_diags(span, MessageKey::CannotAccessFieldsOnUserFunctions, vec![])
                }
                None => no_fields_on(span, "function"),
            }),
        },
        // P685 — Field access em valor-tipo
        Value::Type(t) => match (t, field) {
            (Type::Version, _) => crate::compiler::stdlib::version_type_field(field)
                .ok_or_else(|| type_no_field(span, "version", field, false)),
            (Type::Float, _) => crate::compiler::stdlib::float_type_field(field)
                .ok_or_else(|| type_no_field(span, "float", field, false)),
            (Type::Int, _) => crate::compiler::stdlib::int_type_field(field)
                .ok_or_else(|| type_no_field(span, "int", field, false)),
            (Type::Counter, _) => {
                crate::compiler::stdlib::counter::counter_type_field(field)
                    .ok_or_else(|| type_no_field(span, "counter", field, false))
            }
            (Type::Content, _) => content_type_field(field)
                .ok_or_else(|| type_no_field(span, "content", field, false)),
            (Type::Str, "from-unicode") => {
                Ok(Value::Func(Func::native("str.from-unicode", native_str_from_unicode)))
            }
            (Type::Array, _) => {
                crate::compiler::stdlib::collection_type_field(Type::Array, field)
                    .ok_or_else(|| type_no_field(span, "array", field, true))
            }
            (Type::Dictionary, _) => {
                crate::compiler::stdlib::collection_type_field(Type::Dictionary, field)
                    .ok_or_else(|| type_no_field(span, "dictionary", field, false))
            }
            (Type::Str, _) => {
                crate::compiler::stdlib::collection_type_field(Type::Str, field)
                    .ok_or_else(|| type_no_field(span, "str", field, false))
            }
            (Type::Bytes, _) => {
                crate::compiler::stdlib::collection_type_field(Type::Bytes, field)
                    .ok_or_else(|| type_no_field(span, "bytes", field, false))
            }
            (Type::Arguments, _) => {
                crate::compiler::stdlib::collection_type_field(Type::Arguments, field)
                    .ok_or_else(|| type_no_field(span, "arguments", field, false))
            }
            (
                Type::Direction
                | Type::Angle
                | Type::Function
                | Type::Alignment
                | Type::Duration
                | Type::Length
                | Type::Selector
                | Type::State
                | Type::Location,
                _,
            ) => crate::compiler::eval::call_dispatch::p1284_type_field(t, field)
                .ok_or_else(|| type_no_field(span, t.name(), field, false)),
            (Type::SpotColorant, "tint") => Ok(Value::Func(Func::native(
                "tint",
                crate::compiler::stdlib::color::native_spot_tint,
            ))),
            (Type::Color, _) => crate::compiler::stdlib::color_type_field(field)
                .ok_or_else(|| type_no_field(span, "color", field, true)),
            (Type::Gradient, _) => crate::compiler::stdlib::gradient_type_field(field)
                .ok_or_else(|| type_no_field(span, "gradient", field, true)),
            (Type::Datetime, _) => crate::compiler::stdlib::datetime_type_field(field)
                .ok_or_else(|| type_no_field(span, "datetime", field, false)),
            _ => Err(type_no_field(span, t.name(), field, false)),
        },
        // P679 — Field access em Value::Module
        Value::Module(m) => m.scope().get(field).cloned().ok_or_else(|| {
            key_diags(
                span,
                MessageKey::ModuleNoItem,
                vec![
                    MessageArg::Name(m.name().to_string()),
                    MessageArg::Name(field.to_string()),
                ],
            )
        }),
        // P765a — Field access em Value::Symbol
        Value::Symbol(s) => {
            let modified = s.modified(field).or_else(|| {
                if field != "tri"
                    || s.applied.iter().any(|m| !matches!(m.as_str(), "eq" | "not"))
                {
                    return None;
                }
                let sym_lookup = crate::compiler::stdlib::sym::sym_lookup;
                for name in ["gt", "lt"] {
                    let Some(parent) = sym_lookup(name) else {
                        continue;
                    };
                    let canonical =
                        s.applied.iter().try_fold(parent, |value, modifier| {
                            value.modified(modifier.as_str())
                        });
                    if canonical.as_ref() == Some(&s) {
                        let mut path = name.to_owned();
                        for modifier in &s.applied {
                            path.push('.');
                            path.push_str(modifier.as_str());
                        }
                        path.push_str(".tri");
                        return sym_lookup(&path);
                    }
                }
                None
            });
            modified
                .map(Value::Symbol)
                .ok_or_else(|| key_diags(span, MessageKey::UnknownSymbolModifier, vec![]))
        }
        other @ (Value::Bool(_) | Value::Int(_) | Value::Str(_)) => {
            Err(no_fields_on(span, vanilla_type_name(&other)))
        }
        other => Err(no_fields_on(span, other.type_name())),
    }
}

fn is_presence_content(content: &crate::entities::content::Content) -> bool {
    if content.constructor_heading().is_some() {
        return true;
    }
    // A figure carrying its own `numbering`, `gap` or `outlined` styles.
    if let crate::entities::content::Content::Styled(styled) = content {
        if crate::compiler::realize::figure::is_figure(&styled.body) {
            return true;
        }
    }
    use crate::entities::content::Content;
    match content {
        Content::Image(_)
        | Content::SmartQuote(_)
        | Content::HSpace(_)
        | Content::VSpace(_)
        | Content::Boxed(_)
        | Content::Block(_)
        | Content::Shape(_)
        | Content::ListItem(_)
        | Content::EnumItem(_)
        | Content::TermItem(_)
        | Content::Terms(_)
        | Content::Grid(_)
        | Content::Table(_)
        | Content::GridCell(_)
        | Content::Outline(_) => true,
        Content::Transform(e) => !matches!(
            e.operation,
            crate::entities::elements::transform::TransformOperation::Matrix(_)
        ),
        Content::Located(e) => is_presence_content(&e.body),
        Content::Realized(e) => is_presence_content(&e.visual),
        Content::Source(e) => is_presence_content(&e.body),
        Content::ShowRecipe(e) => is_presence_content(&e.body),
        Content::Text(..)
        | Content::Space
        | Content::SpaceFromNewline
        | Content::Empty
        | Content::Sequence(..)
        | Content::HtmlElem(..)
        | Content::HtmlFrame(..)
        | Content::Par { .. }
        | Content::Styled(..)
        | Content::PageRun(..)
        | Content::Heading(..)
        | Content::Title(..)
        | Content::Strong(..)
        | Content::Emph(..)
        | Content::Raw(..)
        | Content::Link(..)
        | Content::Equation(..)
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
        | Content::OutlineEntry(..)
        | Content::Figure(..)
        | Content::FigureCaption(..)
        | Content::Curve(..)
        | Content::GridHeader(..)
        | Content::GridFooter(..)
        | Content::GridHLine(..)
        | Content::GridVLine(..)
        | Content::SetPage(..)
        | Content::Align(..)
        | Content::Place(..)
        | Content::Flush(..)
        | Content::Divider(..)
        | Content::Quote(..)
        | Content::PdfAttach(..)
        | Content::PdfArtifact(..)
        | Content::Underline(..)
        | Content::Strike(..)
        | Content::Overline(..)
        | Content::SmallCaps { .. }
        | Content::Pad(..)
        | Content::Columns(..)
        | Content::TableCell(..)
        | Content::TableHeader(..)
        | Content::TableFooter(..)
        | Content::TableHLine(..)
        | Content::TableVLine(..)
        | Content::Bibliography(..)
        | Content::Cite(..)
        | Content::Footnote(..)
        | Content::FootnoteEntry(..)
        | Content::Metadata(..)
        | Content::State(..)
        | Content::StateUpdate(..)
        | Content::StateDisplay(..)
        | Content::CounterDisplayCallback(..)
        | Content::Dynamic(..)
        | Content::Document { .. }
        | Content::Asset { .. }
        | Content::ContextBlock(..)
        | Content::Colbreak(..)
        | Content::Hide(..)
        | Content::Pagebreak(..)
        | Content::Parbreak
        | Content::Repeat(..)
        | Content::Stack(..) => false,
    }
}

/// The label wrapper of labelled content, beneath its source wrappers.
fn labelled_content(
    content: &crate::entities::content::Content,
) -> Option<&crate::entities::elements::label::LabelElem> {
    use crate::entities::content::Content;
    if let Content::Label(labelled) = content {
        Some(labelled)
    } else if let Content::Source(e) = content {
        labelled_content(&e.body)
    } else if let Content::Located(e) = content {
        labelled_content(&e.body)
    } else if let Content::ShowRecipe(e) = content {
        labelled_content(&e.body)
    } else {
        None
    }
}

/// `field "{field}" in {element} is not known at this point`.
fn field_not_known(span: Span, field: &str, element: &str) -> Vec<SourceDiagnostic> {
    key_diags(
        span,
        MessageKey::FieldNotKnownYet,
        vec![MessageArg::Name(field.to_string()), MessageArg::Name(element.to_string())],
    )
}

/// `{element} does not have field "{field}"`.
fn element_no_field(span: Span, element: &str, field: &str) -> Vec<SourceDiagnostic> {
    key_diags(
        span,
        MessageKey::ElementNoField,
        vec![MessageArg::Name(element.to_string()), MessageArg::Name(field.to_string())],
    )
}

/// A stroke's field: its value when specified, otherwise `auto`.
pub(in crate::compiler::eval) fn stroke_field(
    stroke: &crate::entities::geometry::Stroke,
    field: &str,
) -> Option<Value> {
    use crate::entities::geometry::{LineCap, LineJoin};
    use crate::entities::paint::Paint;
    let given = &stroke.specified;
    let value =
        |specified: bool, value: Value| if specified { value } else { Value::Auto };
    Some(match field {
        "paint" => value(
            given.paint,
            match &stroke.paint {
                Paint::Solid(color) => Value::Color(color.clone()),
                Paint::Gradient(gradient) => Value::Gradient(gradient.clone()),
                Paint::Tiling(tiling) => {
                    Value::Tiling(std::sync::Arc::new(tiling.clone()))
                }
            },
        ),
        "thickness" => value(given.thickness, Value::Length(stroke.thickness)),
        "cap" => value(
            given.cap,
            Value::Str(
                match stroke.cap {
                    LineCap::Butt => "butt",
                    LineCap::Round => "round",
                    LineCap::Square => "square",
                }
                .into(),
            ),
        ),
        "join" => value(
            given.join,
            Value::Str(
                match stroke.join {
                    LineJoin::Miter => "miter",
                    LineJoin::Round => "round",
                    LineJoin::Bevel => "bevel",
                }
                .into(),
            ),
        ),
        "dash" => value(
            given.dash,
            stroke.declared_dash().map_or(Value::None, |(array, phase)| {
                let array = array
                    .into_iter()
                    .map(|entry| entry.map_or(Value::Str("dot".into()), Value::Length))
                    .collect();
                let mut dict: IndexMap<EcoString, Value, FxBuildHasher> =
                    IndexMap::default();
                dict.insert("array".into(), Value::Array(array));
                dict.insert("phase".into(), Value::Length(phase));
                Value::Dict(dict)
            }),
        ),
        "miter-limit" => value(given.miter_limit, Value::Float(stroke.miter_limit)),
        _ => return None,
    })
}

/// `{owner} does not contain field "{field}"`.
fn value_no_field(span: Span, owner: &str, field: &str) -> Vec<SourceDiagnostic> {
    key_diags(
        span,
        MessageKey::DoesNotContainField,
        vec![MessageArg::Type(owner.to_string()), MessageArg::Name(field.to_string())],
    )
}

/// `type {ty} does not contain field "{field}"` (or with the field in
/// backticks, as the vanilla does for some types).
fn type_no_field(
    span: Span,
    ty: &str,
    field: &str,
    ticks: bool,
) -> Vec<SourceDiagnostic> {
    let key = if ticks {
        MessageKey::TypeDoesNotContainFieldTicks
    } else {
        MessageKey::TypeDoesNotContainField
    };
    key_diags(
        span,
        key,
        vec![MessageArg::Name(ty.to_string()), MessageArg::Name(field.to_string())],
    )
}

/// `cannot access fields on type {ty}`.
fn no_fields_on(span: Span, ty: &str) -> Vec<SourceDiagnostic> {
    key_diags(
        span,
        MessageKey::CannotAccessFieldsOnType,
        vec![MessageArg::Type(ty.to_string())],
    )
}

fn declared_content_field_access(
    content: &crate::entities::content::Content,
    field: &str,
    span: Span,
) -> SourceResult<Value> {
    match content_field(content, field) {
        ContentField::Set(value) => Ok(value),
        ContentField::Unset => Err(field_not_known(span, field, content.elem_name())),
        ContentField::Undeclared => {
            Err(element_no_field(span, content.elem_name(), field))
        }
    }
}

fn is_matrix_or_cell_content(content: &crate::entities::content::Content) -> bool {
    use crate::entities::content::Content;
    match content {
        Content::MathMatrix(_)
        | Content::TableCell(_)
        | Content::MathVec(_)
        | Content::MathCases(_) => true,
        Content::Located(e) => is_matrix_or_cell_content(&e.body),
        Content::Source(e) => is_matrix_or_cell_content(&e.body),
        Content::ShowRecipe(e) => is_matrix_or_cell_content(&e.body),
        Content::Realized(e) => is_matrix_or_cell_content(&e.visual),
        Content::Empty
        | Content::Text(..)
        | Content::Space
        | Content::SpaceFromNewline
        | Content::Parbreak
        | Content::Sequence(..)
        | Content::HtmlElem(..)
        | Content::HtmlFrame(..)
        | Content::Par { .. }
        | Content::Heading(..)
        | Content::Title(..)
        | Content::Strong(..)
        | Content::Emph(..)
        | Content::Raw(..)
        | Content::ListItem(..)
        | Content::EnumItem(..)
        | Content::Link(..)
        | Content::Equation(..)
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
        | Content::MathAccent(..)
        | Content::MathCancel(..)
        | Content::MathUnderline(..)
        | Content::MathOverline(..)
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
        | Content::Styled(..)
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

#[cfg(test)]
mod smartquote_presence_tests {
    use super::*;
    use crate::entities::{content::Content, elements::smartquote::SmartQuoteElem};
    #[test]
    fn smartquote_semantic_direct_field_access_distinguishes_unknown_and_absent() {
        let omitted = Content::SmartQuote(std::sync::Arc::new(SmartQuoteElem {
            double: None,
            enabled: None,
            alternative: None,
            quotes: None,
        }));
        let span = Span::detached();
        let error =
            eval_value_field_access(Value::Content(omitted.clone()), "double", span)
                .unwrap_err();
        assert_eq!(error[0].described(), "FieldNotKnownYet(double, smartquote)");
        assert_eq!(error[0].span, span);
        let error =
            eval_value_field_access(Value::Content(omitted), "other", span).unwrap_err();
        assert_eq!(error[0].described(), "ElementNoField(smartquote, other)");
        assert_eq!(
            eval_value_field_access(
                Value::Content(Content::smartquote(false)),
                "double",
                span
            )
            .unwrap(),
            Value::Bool(false)
        );
    }
}

#[cfg(test)]
mod outline_presence_tests {
    use super::*;
    use crate::entities::content::Content;
    use crate::entities::elements::outline::{OutlineElem, OutlineIndent, OutlineTarget};
    #[test]
    fn outline_indent_direct_field_access_distinguishes_unknown_and_absent() {
        let outline = |given: bool| {
            Value::Content(Content::Outline(std::sync::Arc::new(
                OutlineElem::with_target_and_title_presence(
                    None,
                    false,
                    3,
                    OutlineIndent::Auto,
                    OutlineTarget::Headings,
                )
                .with_indent_presence(given),
            )))
        };
        let span = Span::detached();
        assert_eq!(
            eval_value_field_access(outline(false), "indent", span).unwrap_err()[0]
                .described(),
            "FieldNotKnownYet(indent, outline)"
        );
        assert_eq!(
            eval_value_field_access(outline(true), "indent", span).unwrap(),
            Value::Auto
        );
    }
}

#[cfg(test)]
mod builtin_module_identity_tests {
    use crate::compiler::eval::{
        eval_expression_with_features, eval_with_full_error_target_and_features,
        EvalTarget,
    };
    use crate::contracts::world::World;
    use crate::entities::compiler_features::{Feature, Features};
    use crate::entities::element_registry::ElementRegistry;
    use crate::entities::file_id::FileId;
    use crate::entities::font_book::FontBook;
    use crate::entities::sink::Sink;
    use crate::entities::source::Source;
    use crate::entities::value::Value;
    use crate::entities::world_types::{
        Bytes, Datetime, FileError, FileResult, Font, Library, Route, Routines, Traced,
    };
    use comemo::Track;
    struct TestWorld {
        source: Source,
        library: Library,
        book: FontBook,
    }

    impl World for TestWorld {
        fn library(&self) -> &Library {
            &self.library
        }
        fn book(&self) -> &FontBook {
            &self.book
        }
        fn main(&self) -> FileId {
            self.source.id()
        }
        fn source(&self, _: FileId) -> FileResult<Source> {
            Ok(self.source.clone())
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

    fn features(mask: u8) -> Features {
        let mut features = Features::empty();
        for (bit, feature) in
            [(1, Feature::Html), (2, Feature::A11yExtras), (4, Feature::Bundle)]
        {
            if mask & bit != 0 {
                features.enable(feature);
            }
        }
        features
    }
    fn world(text: &str) -> TestWorld {
        TestWorld {
            source: Source::detached(text).expect("valid Source test fixture"),
            library: Library::new(),
            book: FontBook::new(),
        }
    }

    #[test]
    fn figure_counter_context_none_rejects_contextual_text_fields() {
        for (field, value) in [("size", "11pt"), ("lang", "\"en\"")] {
            let text = format!("#text.{field}");
            let document = world(&text);
            let mut sink = Sink::new();
            let errors = eval_with_full_error_target_and_features(
                &Routines::new(),
                &document,
                Traced::default().track(),
                sink.track_mut(),
                Route::root().track(),
                &document.source,
                &ElementRegistry::new(),
                false,
                EvalTarget::Paged,
                Features::empty(),
            )
            .expect_err(&text);
            assert_eq!(errors.len(), 1);
            assert_eq!(errors[0].described(), "ContextRequired");
            assert_eq!(
                errors[0].described_hints(),
                ["TryWrappingInContext", "ContextShouldWrapDependents"]
            );
            let empty = world("");
            let expression = format!("repr(text.{field})");
            let (result, warnings) =
                eval_expression_with_features(&empty, &expression, Features::empty());
            assert_eq!(result.unwrap(), Value::Str(value.into()), "{expression}");
            assert!(warnings.is_empty());
        }
    }

    #[test]
    fn builtin_module_identity_aliases_closures_and_independent_feature_profiles() {
        let world = world("");
        for mask in 0..8 {
            for (root, field, bit, feature) in [
                ("std", "html", 1, "html"),
                ("std.format", "html", 1, "html"),
                ("format", "html", 1, "html"),
                ("std", "asset", 4, "bundle"),
                ("std.format", "bundle", 4, "bundle"),
                ("format", "bundle", 4, "bundle"),
            ] {
                for expr in [format!("{root}.{field}"), format!("{{ let s = {root}; s.{field} }}"),
                    format!("{{ let s = {root}; let get() = s.{field}; let std = \"shadow\"; get() }}")] {
                    let (result, _) = eval_expression_with_features(&world, &expr, features(mask));
                    if mask & bit == 0 {
                        let errors = result.expect_err(&expr);
                        assert_eq!(errors.len(), 1);
                        assert_eq!(errors[0].described(), format!("FieldFeatureNotEnabled({field}, {feature})"), "{expr}/{mask}");
                        assert_eq!(errors[0].described_hints(), [format!("TryEnablingFeature({feature})"), "SeeCompilerFeatures".into()]);
                    } else {
                        assert!(matches!(result, Ok(Value::Func(_))), "{expr}/{mask}: {result:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn builtin_module_identity_dictionaries_keep_user_fields_in_all_profiles() {
        let world = world("");
        for mask in 0..8 {
            for field in ["html", "asset", "bundle"] {
                let expr = format!("{{ let std = ({field}: 42); std.{field} }}");
                let (result, _) =
                    eval_expression_with_features(&world, &expr, features(mask));
                assert_eq!(result.unwrap(), Value::Int(42));
            }
        }
    }

    #[test]
    fn builtin_module_identity_document_gate_anchors_before_call_or_set_arguments() {
        for text in [
            "#std.html",
            "#let s = std\n#s.html",
            "#std.html(panic(\"argument executed\"))",
            "#set std.html(pretty: panic(\"argument executed\"))",
        ] {
            for target in [EvalTarget::Paged, EvalTarget::Html, EvalTarget::Bundle] {
                let world = world(text);
                let mut sink = Sink::new();
                let result = eval_with_full_error_target_and_features(
                    &Routines::new(),
                    &world,
                    Traced::default().track(),
                    sink.track_mut(),
                    Route::root().track(),
                    &world.source,
                    &ElementRegistry::new(),
                    false,
                    target,
                    Features::empty(),
                );
                let errors = result.expect_err(text);
                assert_eq!(errors.len(), 1, "{text}: {errors:?}");
                assert_eq!(
                    errors[0].described(),
                    "FieldFeatureNotEnabled(html, html)",
                    "{text}"
                );
                let start = text.find("html").unwrap();
                assert_eq!(
                    world.source.span_byte_range(errors[0].span),
                    Some(start..start + 4),
                    "{text}"
                );
                assert_eq!(
                    errors[0].described_hints(),
                    ["TryEnablingFeature(html)", "SeeCompilerFeatures"]
                );
                assert!(errors[0].trace.is_empty());
            }
        }
    }
}

#[cfg(test)]
mod v16_c_structural_tests {
    use super::*;

    use crate::entities::content::{
        Content, LocatedContent, RealizedContent, ShowRecipeContent,
    };
    use std::sync::Arc;
    #[test]
    fn v16_c_matrix_cell_carriers_preserve_presence_and_snapshot_barrier() {
        let span = Span::from_range(
            crate::entities::file_id::FileId::from_raw(
                std::num::NonZeroU16::new(1).unwrap(),
            ),
            2..7,
        );
        for (leaf, field) in [
            (Content::math_matrix(vec![vec![Content::text("x")]], ('(', ')')), "align"),
            (Content::table_cell(Content::text("x"), None, None, None, None), "x"),
        ] {
            let location = crate::entities::locator::Locator::new().next();
            let carriers = [
                leaf.clone(),
                leaf.clone().with_source_span(span),
                Content::Located(Arc::new(LocatedContent {
                    location,
                    body: leaf.clone(),
                })),
                Content::ShowRecipe(Arc::new(ShowRecipeContent {
                    body: leaf.clone(),
                    textual: false,
                    context_id_floor: 0,
                    rules: Arc::from([]),
                    styles: crate::entities::style_chain::StyleChain::default_chain(),
                    guards: vec![],
                    file: span.id().unwrap(),
                })),
                Content::Realized(Arc::new(RealizedContent {
                    original: Content::text("hidden"),
                    visual: leaf.clone(),
                })),
            ];
            for c in carriers {
                assert!(is_matrix_or_cell_content(&c));
                let errors =
                    eval_value_field_access(Value::Content(c.clone()), field, span)
                        .unwrap_err();
                assert!(errors[0].described().starts_with("FieldNotKnownYet"));
                assert_eq!(errors[0].span, span);
                let errors =
                    eval_value_field_access(Value::Content(c), "__missing", span)
                        .unwrap_err();
                assert!(errors[0].described().starts_with("ElementNoField"));
            }
            assert!(!is_matrix_or_cell_content(&Content::styled(
                leaf.clone(),
                crate::entities::style::Styles::new()
            )));
            assert!(!is_matrix_or_cell_content(&Content::Realized(Arc::new(
                RealizedContent { original: leaf, visual: Content::text("visible") }
            ))));
            let snapshot = Value::LocatedContent(
                crate::entities::value::IntrospectedContent::new(
                    Content::text("real"),
                    Some(Default::default()),
                ),
                location,
            );
            assert!(eval_value_field_access(snapshot, "text", span).is_err());
        }
        assert_eq!(
            eval_value_field_access(Value::Content(Content::text("real")), "text", span)
                .unwrap(),
            Value::Str("real".into())
        );
    }
}

#[cfg(test)]
mod import_sources_package_tests {
    use super::*;

    const TYPES: &[Type] = &[
        Type::None,
        Type::Auto,
        Type::Bool,
        Type::Int,
        Type::Float,
        Type::Str,
        Type::Array,
        Type::Dictionary,
        Type::Module,
        Type::Datetime,
        Type::Function,
        Type::Content,
        Type::Length,
        Type::Ratio,
        Type::Relative,
        Type::Angle,
        Type::Color,
        Type::Stroke,
        Type::Fraction,
        Type::Alignment,
        Type::Location,
        Type::Gradient,
        Type::Regex,
        Type::Tiling,
        Type::Bytes,
        Type::Decimal,
        Type::Duration,
        Type::Version,
        Type::Selector,
        Type::Symbol,
        Type::Arguments,
        Type::State,
        Type::Counter,
        Type::Label,
        Type::Direction,
        Type::Path,
        Type::Type,
        Type::SpotColorant,
    ];

    #[test]
    fn every_type_scope_member_resolves_through_field_access() {
        for &ty in TYPES {
            let scope = ValueScope::Type(ty);
            for name in type_scope_names(ty) {
                assert!(scope.get(name).is_some(), "{}.{name}", ty.name());
            }
            assert_eq!(
                scope.members().len(),
                type_scope_names(ty).len(),
                "{}",
                ty.name()
            );
            assert!(scope.get("construct").is_none());
        }
    }

    #[test]
    fn only_modules_functions_and_types_are_scoped() {
        assert!(matches!(value_scope(&Value::Int(1)), Err(NoScope::NotScoped)));
        assert!(matches!(
            value_scope(&Value::Type(Type::Array)),
            Ok(ValueScope::Type(Type::Array))
        ));
    }
}

/// The get-rule element of `target.field`, when the field is a get rule.
fn get_rule_element(target: &Value, field: &str) -> Option<&'static str> {
    use crate::compiler::eval::rules::set_schema;
    let Value::Func(function) = target else { return None };
    if function.namespace().is_some_and(|scope| scope.get(field).is_some()) {
        return None;
    }
    let element = set_schema::get_key(set_schema::element_key(function)?);
    set_schema::readable(element, field).then_some(element)
}

fn context_unknown(span: crate::entities::span::Span) -> Vec<SourceDiagnostic> {
    context_required_diags(span)
}

/// The error for calling a get-rule field as a method.
pub(in crate::compiler::eval) fn get_rule_callee_error(
    target: &Value,
    access: crate::entities::ast::expr::FieldAccess<'_>,
    math: bool,
    ctx: &mut EvalContext,
    engine: &mut Engine<'_>,
) -> Option<Vec<SourceDiagnostic>> {
    use crate::entities::ast::AstNode;
    let field = access.field().as_str();
    let element = match (target, field) {
        (Value::Func(function), "size" | "lang") if function.name() == Some("text") => {
            "text"
        }
        _ => get_rule_element(target, field)?,
    };
    if !ctx.styles_known() {
        return Some(context_unknown(access.field().span()));
    }
    let value =
        crate::compiler::eval::rules::set_schema::get(element, field, ctx, engine);
    let full_text = access.to_untyped().clone().into_text();
    let function = matches!(value, Some(Ok(Value::Func(_))));
    let hint = if function && math {
        Message::new(
            MessageKey::TryCallStoredFunctionMath,
            vec![MessageArg::Text(full_text.to_string())],
        )
    } else if function {
        Message::new(
            MessageKey::TryCallStoredFunction,
            vec![MessageArg::Text(full_text.to_string())],
        )
    } else if math {
        Message::new(MessageKey::TryAddSpaceBeforeParens, vec![])
    } else {
        Message::new(
            MessageKey::TryAccessFieldRemovingArguments,
            vec![
                MessageArg::Name(field.to_string()),
                MessageArg::Text(full_text.to_string()),
            ],
        )
    };
    Some(vec![key_diag(
        access.span(),
        MessageKey::NotValidMethodForType,
        vec![
            MessageArg::Name(field.to_string()),
            MessageArg::Name("function".to_string()),
        ],
    )
    .with_hint(hint)])
}

#[cfg(test)]
mod script_evaluation_parity_tests {
    use crate::entities::value::Value;

    #[derive(Default)]
    struct TestWorld {
        library: crate::entities::world_types::Library,
        book: crate::entities::font_book::FontBook,
    }
    impl crate::contracts::world::World for TestWorld {
        fn library(&self) -> &crate::entities::world_types::Library {
            &self.library
        }
        fn book(&self) -> &crate::entities::font_book::FontBook {
            &self.book
        }
        fn main(&self) -> crate::entities::file_id::FileId {
            crate::entities::file_id::FileId::from_raw(
                std::num::NonZeroU16::new(1).unwrap(),
            )
        }
        fn source(
            &self,
            _: crate::entities::file_id::FileId,
        ) -> crate::entities::world_types::FileResult<crate::entities::source::Source>
        {
            Err(crate::entities::world_types::FileError::NotFound(Default::default()))
        }
        fn file(
            &self,
            _: crate::entities::file_id::FileId,
        ) -> crate::entities::world_types::FileResult<crate::entities::world_types::Bytes>
        {
            Err(crate::entities::world_types::FileError::NotFound(Default::default()))
        }
        fn font(&self, _: usize) -> Option<crate::entities::world_types::Font> {
            None
        }
        fn today(
            &self,
            _: Option<crate::entities::duration::Duration>,
        ) -> Option<crate::entities::world_types::Datetime> {
            None
        }
    }

    fn holds(expression: &str) {
        let (result, _) =
            crate::compiler::eval::eval_expression(&TestWorld::default(), expression);
        assert_eq!(
            result.unwrap_or_else(|errors| panic!("{expression}: {errors:?}")),
            Value::Bool(true),
            "{expression}"
        );
    }

    #[test]
    fn stroke_fields_are_auto_unless_specified() {
        holds("stroke(red).thickness == auto");
        holds("stroke(2pt).paint == auto");
        holds("(1em + blue).cap == auto");
        holds("(1em + blue).join == auto");
        holds("(1em + blue).dash == auto");
        holds("(1em + blue).miter-limit == auto");
        holds("(1em + blue).thickness == 1em");
        holds(r#"stroke((cap: "round", paint: blue)).cap == "round""#);
        holds(r#"stroke(join: "bevel").join == "bevel""#);
        holds("stroke(dash: none).dash == none");
        holds("stroke(miter-limit: 5.0).miter-limit == 5.0");
    }

    #[test]
    fn shapes_expose_the_fields_given_to_their_constructor() {
        holds(r##"repr(rect(stroke: red).stroke) == "rgb(\"#ff4136\")""##);
        holds(
            r##"repr(rect(stroke: (left: red)).stroke) == "(left: rgb(\"#ff4136\"))""##,
        );
        holds(
            r#"{ let s = rect(stroke: (x: 1pt, rest: red)).stroke; s.keys() == ("left", "top", "right", "bottom") and s.left == stroke(1pt) and s.top == stroke(red) }"#,
        );
        holds(
            r#"repr(square(size: 2pt).fields()) == "(width: 0% + 2pt, height: 0% + 2pt)""#,
        );
        holds(r#"repr(circle(radius: 2pt).width) == "0% + 4pt""#);
        holds(r#"repr(rect(radius: (top-left: 1pt)).radius) == "(top-left: 0% + 1pt)""#);
        holds(
            r#"repr(rect(outset: (x: 1pt)).outset) == "(left: 0% + 1pt, right: 0% + 1pt)""#,
        );
        holds(
            r#"repr(ellipse(height: 2pt)[a].fields()) == "(height: 0% + 2pt, body: [a])""#,
        );
        holds(
            r#"repr(line(start: (1pt, 2pt), angle: 10deg).fields()) == "(start: (0% + 1pt, 0% + 2pt), angle: 10deg)""#,
        );
        holds(
            r#"repr(polygon(fill: red, (0pt, 0pt), (1pt, 2pt)).vertices) == "((0% + 0pt, 0% + 0pt), (0% + 1pt, 0% + 2pt))""#,
        );
        holds(
            r#"curve(fill-rule: "even-odd", curve.move((0pt, 0pt))).fill-rule == "even-odd""#,
        );
        holds(r#"repr(line(length: 5pt).length) == "0% + 5pt""#);
        holds("rect(stroke: 4em + 2pt).stroke.thickness == 4em + 2pt");
        holds(r#"rect().has("stroke") == false and rect().fields() == (:)"#);
        holds(r#"rect(fill: red).at("stroke", default: 3) == 3"#);
    }

    #[test]
    fn dash_lengths_keep_their_font_relative_part() {
        holds(
            r#"stroke(dash: (3pt, "dot", 4em)).dash == (array: (3pt, "dot", 4em), phase: 0pt)"#,
        );
        holds(
            r#"stroke((dash: (array: (3pt, "dot", 4em), phase: 5em))).dash == (array: (3pt, "dot", 4em), phase: 5em)"#,
        );
        holds(
            r#"repr(stroke(dash: (array: (3pt, 4em), phase: 2em))) == "(dash: (array: (3pt, 4em), phase: 2em))""#,
        );
        holds("stroke(dash: (3pt, 4em)) != stroke(dash: (3pt, 40pt))");
    }

    #[test]
    fn blocks_take_one_stroke_per_side() {
        holds("type(block(stroke: (left: 1.5pt + luma(180)))[x]) == content");
        holds("type(block(stroke: (x: red, top: 1pt, rest: none))[x]) == content");
    }

    #[test]
    fn script_evaluation_arguments_named_fields() {
        holds(
            r#"{ let args = arguments(0, a: 2, b: arguments(5, c: 4)); args.a == 2 and args.b.c == 4 }"#,
        );
    }

    #[test]
    fn labelled_content_exposes_its_label_and_its_element_fields() {
        holds("[Hello<hi>].label == <hi>");
        holds("[#[A *B* C]<hi>].label == <hi>");
        holds("[#text(red)[Hello]<hi>].label == <hi>");
        holds(r#"str([Hmm<hey>].label) == "hey""#);
        holds(r#"[Hello<hi>].text == "Hello""#);
    }

    #[test]
    fn located_labelled_content_exposes_its_label_and_its_element_fields() {
        use crate::entities::content::Content;
        use crate::entities::span::Span;
        use crate::entities::value::IntrospectedContent;
        let location = crate::entities::locator::Locator::new().next();
        let located = |field: &str| {
            super::eval_value_field_access(
                Value::LocatedContent(
                    IntrospectedContent::new(
                        Content::label_auto("lab", Content::text("Hello")),
                        None,
                    ),
                    location,
                ),
                field,
                Span::detached(),
            )
        };
        assert_eq!(located("text").ok(), Some(Value::Str("Hello".into())));
        assert_eq!(
            located("label").ok(),
            Some(Value::Label(crate::entities::label::Label("lab".into())))
        );
    }
}

//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/eval/rules/set/schema.md
//! @prompt-hash 796c6b7b
//! @layer L1
//! @updated 2026-11-24
//!
//! Propriedades configuráveis por elemento e os tipos que cada uma admite.

use crate::compiler::eval::bindings::native_element_fields;
use crate::compiler::stdlib::{
    caption_position, check_first_line_indent, check_justification_limits,
    check_numbering_pattern, expected_diag, found_length_diags, math_vec_delim,
    raw_align, unexpected_arg_diags, unexpected_named_diags,
};
use crate::entities::args::{ArgOccurrence, Args};
use crate::entities::func::{Func, FuncRepr};
use crate::entities::layout_types::Length;
use crate::entities::rel::Rel;
use crate::entities::source_result::SourceResult;
use crate::entities::span::Span;
use crate::entities::value::Value;
use ecow::EcoString;

type Dict = indexmap::IndexMap<EcoString, Value, rustc_hash::FxBuildHasher>;

/// Chave do elemento nativo, pela identidade da função.
pub(in crate::compiler::eval) fn element_key(function: &Func) -> Option<&'static str> {
    if matches!(function.repr(), FuncRepr::With(_)) {
        return None;
    }
    let (name, fields, _) = native_element_fields(function)?;
    let has = |field: &str| fields.contains(&field);
    Some(match name {
        "cell" => "grid.cell",
        "hline" => "grid.hline",
        "vline" => "grid.vline",
        "header" => "grid.header",
        "footer" => "grid.footer",
        "caption" => "figure.caption",
        "entry" if has("note") => "footnote.entry",
        "entry" => "outline.entry",
        "line" if has("length") => "line",
        "line" if has("numbering") => "par.line",
        "line" => "curve.line",
        "move" if has("dx") => "move",
        "move" => "curve.move",
        "close" => "curve.close",
        "cubic" => "curve.cubic",
        "quad" => "curve.quad",
        "attach" if has("base") => "math.attach",
        "attach" => "pdf.attach",
        "artifact" => "pdf.artifact",
        "accent" => "math.accent",
        "cancel" => "math.cancel",
        "cases" => "math.cases",
        "equation" => "math.equation",
        "frac" => "math.frac",
        "limits" => "math.limits",
        "lr" => "math.lr",
        "mat" => "math.mat",
        "op" => "math.op",
        "stretch" => "math.stretch",
        "vec" => "math.vec",
        other => other,
    })
}

/// Confere nomes e tipos. Elementos fora da tabela não são conferidos.
pub(in crate::compiler::eval::rules) fn check(
    element: &str,
    args: &Args,
) -> SourceResult<()> {
    let Some(schema) = properties(element) else { return Ok(()) };
    let mut alignment = element == "place";
    for arg in args.occurrence_sequence() {
        if alignment
            && arg.name.is_none()
            && matches!(arg.value, Value::Align(_) | Value::Auto)
        {
            alignment = false;
            continue;
        }
        check_argument(element, schema, &arg, args)?;
    }
    Ok(())
}

fn check_argument(
    element: &str,
    schema: &[(&str, &str)],
    arg: &ArgOccurrence,
    args: &Args,
) -> SourceResult<()> {
    let Some(name) = arg.name.as_deref() else {
        return if matches!(element, "columns" | "rotate" | "scale") {
            Ok(())
        } else {
            Err(unexpected_arg_diags(arg.span.or(args.span)))
        };
    };
    let Some((_, types)) = schema.iter().find(|(property, _)| *property == name) else {
        return Err(unexpected_named_diags(arg.span.or(args.span), name));
    };
    if types.is_empty() || admits(types, &arg.value) {
        return check_content(element, name, &arg.value, arg.value_span.or(args.span));
    }
    let literal = types.contains('"') && matches!(arg.value, Value::Str(_));
    let accepted: Vec<&str> = type_names(types).collect();
    let span = arg.value_span.or(args.span);
    if literal {
        return Err(vec![expected_diag(span, &accepted)]);
    }
    Err(found_length_diags(span, &accepted, &arg.value))
}

fn check_content(
    element: &str,
    name: &str,
    value: &Value,
    span: Span,
) -> SourceResult<()> {
    match (element, name) {
        (_, "numbering") => check_numbering_pattern(value, span),
        ("par", "first-line-indent") => check_first_line_indent(value, span),
        ("par", "justification-limits") => check_justification_limits(value, span),
        ("figure.caption", "position") => caption_position(value, span).map(drop),
        ("raw", "align") => raw_align(value, span).map(drop),
        ("math.vec", "delim") => math_vec_delim(value, span).map(drop),
        _ => Ok(()),
    }
}

fn type_names(types: &str) -> impl Iterator<Item = &str> {
    types
        .split(", ")
        .flat_map(|part| part.split(" or "))
        .map(|part| part.trim_start_matches("or "))
}

fn admits_type_name(types: &str, name: &str) -> bool {
    type_names(types).any(|ty| ty == name)
}

fn admits(types: &str, value: &Value) -> bool {
    type_names(types).any(|ty| admits_type(ty, value))
}

fn admits_type(ty: &str, value: &Value) -> bool {
    if let Some(literal) = ty.strip_prefix('"').and_then(|ty| ty.strip_suffix('"')) {
        return matches!(value, Value::Str(text) if text.as_str() == literal);
    }
    match ty {
        "alignment" => matches!(value, Value::Align(_)),
        "angle" => matches!(value, Value::Angle(_)),
        "array" => matches!(value, Value::Array(_)),
        "auto" => matches!(value, Value::Auto),
        "boolean" => matches!(value, Value::Bool(_)),
        "bytes" => matches!(value, Value::Bytes(_)),
        "color" => matches!(value, Value::Color(_)),
        "content" => matches!(
            value,
            Value::Content(_)
                | Value::LocatedContent(..)
                | Value::Str(_)
                | Value::Symbol(_)
                | Value::None
        ),
        "datetime" => matches!(value, Value::Datetime(_)),
        "dictionary" => matches!(value, Value::Dict(_)),
        "direction" => matches!(value, Value::Dir(_)),
        "fraction" => matches!(value, Value::Fraction(_)),
        "function" => matches!(value, Value::Func(_) | Value::Type(_)),
        "gradient" => matches!(value, Value::Gradient(_)),
        "integer" => matches!(value, Value::Int(_)),
        "label" => matches!(value, Value::Label(_)),
        "length" => matches!(value, Value::Length(_)),
        "location" => matches!(value, Value::Location(_)),
        "none" => matches!(value, Value::None),
        "path" => matches!(value, Value::Path(_)),
        "ratio" => matches!(value, Value::Ratio(_)),
        "relative length" => {
            matches!(value, Value::Length(_) | Value::Ratio(_) | Value::Relative(_))
        }
        "selector" => matches!(value, Value::Selector(_)),
        "string" => matches!(value, Value::Str(_) | Value::Symbol(_)),
        "stroke" => matches!(value, Value::Stroke(_)),
        "symbol" => matches!(value, Value::Symbol(_)),
        "tiling" => matches!(value, Value::Tiling(_)),
        _ => false,
    }
}

#[rustfmt::skip]
fn properties(element: &str) -> Option<&'static [(&'static str, &'static str)]> {
    Some(match element {
    "bibliography" => &[
        ("full", "boolean"),
        ("group", "string, auto, or none"),
        ("style", ""),
        ("target", "label, function, location, selector, or auto"),
        ("title", "content, none, or auto"),
    ],
    "block" => &[
        ("above", "relative length, fraction, or auto"),
        ("below", "relative length, fraction, or auto"),
        ("breakable", "boolean"),
        ("clip", "boolean"),
        ("fill", "color, gradient, tiling, or none"),
        ("height", "auto, relative length, or fraction"),
        ("inset", "relative length or dictionary"),
        ("outset", "relative length or dictionary"),
        ("radius", "relative length or dictionary"),
        ("spacing", "relative length, fraction, or auto"),
        ("sticky", "boolean"),
        ("stroke", "length, color, gradient, tiling, dictionary, stroke, or none"),
        ("width", "relative length or auto"),
    ],
    "box" => &[
        ("baseline", "alignment, auto, relative length, or dictionary"),
        ("clip", "boolean"),
        ("fill", "color, gradient, tiling, or none"),
        ("height", "relative length or auto"),
        ("inset", "relative length or dictionary"),
        ("outset", "relative length or dictionary"),
        ("radius", "relative length or dictionary"),
        ("stroke", "length, color, gradient, tiling, dictionary, stroke, or none"),
        ("width", "auto, relative length, or fraction"),
    ],
    "circle" => &[
        ("fill", "color, gradient, tiling, or none"),
        ("height", "auto, relative length, or fraction"),
        ("inset", "relative length or dictionary"),
        ("outset", "relative length or dictionary"),
        ("radius", "length or auto"),
        ("stroke", "length, color, gradient, tiling, dictionary, stroke, none, or auto"),
        ("width", "relative length or auto"),
    ],
    "cite" => &[
        ("form", "\"normal\", \"prose\", \"full\", \"author\", \"year\", or none"),
        ("style", ""),
        ("supplement", "content or none"),
    ],
    "colbreak" => &[
        ("weak", "boolean"),
    ],
    "columns" => &[
        ("balanced", "boolean"),
        ("gutter", "relative length"),
        ("separator", "content or none"),
    ],
    "curve" => &[
        ("fill", "color, gradient, tiling, or none"),
        ("fill-rule", "\"non-zero\" or \"even-odd\""),
        ("stroke", "length, color, gradient, tiling, dictionary, stroke, none, or auto"),
    ],
    "curve.close" => &[
        ("mode", "\"smooth\" or \"straight\""),
    ],
    "curve.cubic" => &[
        ("relative", "boolean"),
    ],
    "curve.quad" => &[
        ("relative", "boolean"),
    ],
    "document" => &[
        ("author", "string or array"),
        ("date", "datetime, none, or auto"),
        ("description", "content or none"),
        ("format", "\"pdf\", \"png\", \"svg\", \"html\", or auto"),
        ("keywords", "string or array"),
        ("title", "content or none"),
    ],
    "ellipse" => &[
        ("fill", "color, gradient, tiling, or none"),
        ("height", "auto, relative length, or fraction"),
        ("inset", "relative length or dictionary"),
        ("outset", "relative length or dictionary"),
        ("stroke", "length, color, gradient, tiling, dictionary, stroke, none, or auto"),
        ("width", "relative length or auto"),
    ],
    "enum" => &[
        ("body-indent", "length"),
        ("full", "boolean"),
        ("indent", "length"),
        ("number-align", "alignment"),
        ("numbering", "string or function"),
        ("reversed", "boolean"),
        ("spacing", "length or auto"),
        ("start", "integer or auto"),
        ("tight", "boolean"),
    ],
    "figure" => &[
        ("alt", "string or none"),
        ("caption", "content or none"),
        ("gap", "length"),
        ("kind", "function, string, or auto"),
        ("numbering", "string, function, or none"),
        ("outlined", "boolean"),
        ("placement", "alignment, auto, or none"),
        ("scope", "\"column\" or \"parent\""),
        ("supplement", "content, function, none, or auto"),
    ],
    "figure.caption" => &[
        ("position", "alignment"),
        ("separator", "content or auto"),
    ],
    "footnote" => &[
        ("numbering", "string or function"),
    ],
    "footnote.entry" => &[
        ("clearance", "length"),
        ("gap", "length"),
        ("indent", "length"),
        ("separator", "content"),
    ],
    "grid" => &[
        ("align", "alignment, auto, array, or function"),
        ("column-gutter", "auto, relative length, fraction, integer, or array"),
        ("columns", "auto, relative length, fraction, integer, or array"),
        ("fill", "color, gradient, tiling, none, array, or function"),
        ("gutter", "auto, relative length, fraction, integer, or array"),
        ("inset", "relative length, dictionary, array, or function"),
        ("row-gutter", "auto, relative length, fraction, integer, or array"),
        ("rows", "auto, relative length, fraction, integer, or array"),
        ("stroke", "length, color, gradient, tiling, dictionary, stroke, none, array, or function"),
    ],
    "grid.cell" => &[
        ("align", "alignment or auto"),
        ("breakable", "boolean or auto"),
        ("colspan", "integer"),
        ("fill", "color, gradient, tiling, none, or auto"),
        ("inset", "relative length, dictionary, or auto"),
        ("rowspan", "integer"),
        ("stroke", "length, color, gradient, tiling, dictionary, stroke, or none"),
        ("x", "integer or auto"),
        ("y", "integer or auto"),
    ],
    "grid.footer" => &[
        ("repeat", "boolean"),
    ],
    "grid.header" => &[
        ("level", "integer"),
        ("repeat", "boolean"),
    ],
    "grid.hline" => &[
        ("end", "integer or none"),
        ("position", "alignment"),
        ("start", "integer"),
        ("stroke", "length, color, gradient, tiling, dictionary, stroke, or none"),
        ("y", "integer or auto"),
    ],
    "grid.vline" => &[
        ("end", "integer or none"),
        ("position", "alignment"),
        ("start", "integer"),
        ("stroke", "length, color, gradient, tiling, dictionary, stroke, or none"),
        ("x", "integer or auto"),
    ],
    "h" => &[
        ("weak", "boolean"),
    ],
    "heading" => &[
        ("bookmarked", "boolean or auto"),
        ("depth", "integer"),
        ("hanging-indent", "length or auto"),
        ("level", "integer or auto"),
        ("numbering", "string, function, or none"),
        ("offset", "integer"),
        ("outlined", "boolean"),
        ("supplement", "content, function, none, or auto"),
    ],
    "highlight" => &[
        ("bottom-edge", "\"baseline\", \"descender\", \"bounds\", or length"),
        ("extent", "length"),
        ("fill", "color, gradient, tiling, or none"),
        ("radius", "relative length or dictionary"),
        ("stroke", "length, color, gradient, tiling, dictionary, stroke, or none"),
        ("top-edge", "\"ascender\", \"cap-height\", \"x-height\", \"baseline\", \"bounds\", or length"),
    ],
    "image" => &[
        ("alt", "string or none"),
        ("fit", "\"cover\", \"contain\", or \"stretch\""),
        ("format", "\"png\", \"jpg\", \"gif\", \"webp\", dictionary, \"svg\", \"pdf\", or auto"),
        ("height", "auto, relative length, or fraction"),
        ("icc", "path, string, bytes, or auto"),
        ("page", "integer"),
        ("scaling", "\"smooth\", \"pixelated\", or auto"),
        ("width", "relative length or auto"),
    ],
    "line" => &[
        ("angle", "angle"),
        ("end", "array or none"),
        ("length", "relative length"),
        ("start", "array"),
        ("stroke", "length, color, gradient, tiling, dictionary, or stroke"),
    ],
    "linebreak" => &[
        ("justify", "boolean"),
    ],
    "list" => &[
        ("body-indent", "length"),
        ("indent", "length"),
        ("marker", "content, array, or function"),
        ("marker-align", "alignment"),
        ("spacing", "length or auto"),
        ("tight", "boolean"),
    ],
    "math.accent" => &[
        ("dotless", "boolean"),
        ("size", "relative length"),
    ],
    "math.attach" => &[
        ("b", "content or none"),
        ("bl", "content or none"),
        ("br", "content or none"),
        ("t", "content or none"),
        ("tl", "content or none"),
        ("tr", "content or none"),
    ],
    "math.cancel" => &[
        ("angle", "angle, function, or auto"),
        ("background", "boolean"),
        ("cross", "boolean"),
        ("inverted", "boolean"),
        ("length", "relative length"),
        ("stroke", "length, color, gradient, tiling, dictionary, or stroke"),
    ],
    "math.cases" => &[
        ("delim", "array, none, symbol, or string"),
        ("gap", "relative length"),
        ("reverse", "boolean"),
    ],
    "math.equation" => &[
        ("alt", "string or none"),
        ("block", "boolean"),
        ("number-align", "alignment"),
        ("numbering", "string, function, or none"),
        ("supplement", "content, function, none, or auto"),
    ],
    "math.frac" => &[
        ("style", "\"vertical\", \"skewed\", or \"horizontal\""),
    ],
    "math.limits" => &[
        ("inline", "boolean"),
    ],
    "math.lr" => &[
        ("size", "relative length"),
    ],
    "math.mat" => &[
        ("align", "alignment"),
        ("augment", "integer, dictionary, or none"),
        ("column-gap", "relative length"),
        ("delim", "array, none, symbol, or string"),
        ("gap", "relative length"),
        ("row-gap", "relative length"),
    ],
    "math.op" => &[
        ("limits", "boolean"),
    ],
    "math.stretch" => &[
        ("size", "relative length"),
    ],
    "math.vec" => &[
        ("align", "alignment"),
        ("delim", "array, none, symbol, or string"),
        ("gap", "relative length"),
    ],
    "move" => &[
        ("dx", "relative length"),
        ("dy", "relative length"),
    ],
    "outline" => &[
        ("depth", "integer or none"),
        ("indent", "relative length, function, or auto"),
        ("target", "label, function, location, or selector"),
        ("title", "content, none, or auto"),
    ],
    "outline.entry" => &[
        ("fill", "content or none"),
    ],
    "overline" => &[
        ("background", "boolean"),
        ("evade", "boolean"),
        ("extent", "length"),
        ("offset", "length or auto"),
        ("stroke", "length, color, gradient, tiling, dictionary, stroke, or auto"),
    ],
    "pad" => &[
        ("bottom", "relative length"),
        ("left", "relative length"),
        ("rest", "relative length"),
        ("right", "relative length"),
        ("top", "relative length"),
        ("x", "relative length"),
        ("y", "relative length"),
    ],
    "pagebreak" => &[
        ("to", "\"even\", \"odd\", or none"),
        ("weak", "boolean"),
    ],
    "par" => &[
        ("first-line-indent", "length or dictionary"),
        ("hanging-indent", "length"),
        ("justification-limits", "dictionary"),
        ("justify", "boolean"),
        ("leading", "length"),
        ("linebreaks", "\"simple\", \"optimized\", or auto"),
        ("spacing", "length"),
    ],
    "par.line" => &[
        ("number-align", "alignment or auto"),
        ("number-clearance", "length or auto"),
        ("number-margin", "alignment"),
        ("numbering", "string, function, or none"),
        ("numbering-scope", "\"document\" or \"page\""),
    ],
    "pdf.artifact" => &[
        ("kind", "\"header\", \"footer\", \"watermark\", \"page-number\", \"line-number\", \"redaction\", \"bates\", \"page\", \"pagination-other\", \"layout\", \"background\", or \"other\""),
    ],
    "place" => &[
        ("clearance", "length"),
        ("dx", "relative length"),
        ("dy", "relative length"),
        ("float", "boolean"),
        ("scope", "\"column\" or \"parent\""),
    ],
    "polygon" => &[
        ("fill", "color, gradient, tiling, or none"),
        ("fill-rule", "\"non-zero\" or \"even-odd\""),
        ("stroke", "length, color, gradient, tiling, dictionary, stroke, none, or auto"),
    ],
    "quote" => &[
        ("attribution", "content, label, or none"),
        ("block", "boolean"),
        ("quotes", "boolean or auto"),
    ],
    "raw" => &[
        ("align", "alignment"),
        ("block", "boolean"),
        ("lang", "string or none"),
        ("syntaxes", "path, string, bytes, or array"),
        ("tab-size", "integer"),
        ("theme", "path, string, bytes, none, or auto"),
    ],
    "rect" => &[
        ("fill", "color, gradient, tiling, or none"),
        ("height", "auto, relative length, or fraction"),
        ("inset", "relative length or dictionary"),
        ("outset", "relative length or dictionary"),
        ("radius", "relative length or dictionary"),
        ("stroke", "length, color, gradient, tiling, dictionary, stroke, none, or auto"),
        ("width", "relative length or auto"),
    ],
    "ref" => &[
        ("form", "\"normal\" or \"page\""),
        ("supplement", "content, function, none, or auto"),
    ],
    "repeat" => &[
        ("gap", "length"),
        ("justify", "boolean"),
    ],
    "rotate" => &[
        ("origin", "alignment"),
        ("reflow", "boolean"),
    ],
    "scale" => &[
        ("origin", "alignment"),
        ("reflow", "boolean"),
        ("x", "ratio, length, or auto"),
        ("y", "ratio, length, or auto"),
    ],
    "skew" => &[
        ("ax", "angle"),
        ("ay", "angle"),
        ("origin", "alignment"),
        ("reflow", "boolean"),
    ],
    "smallcaps" => &[
        ("all", "boolean"),
    ],
    "smartquote" => &[
        ("alternative", "boolean"),
        ("double", "boolean"),
        ("enabled", "boolean"),
        ("quotes", "dictionary, array, string, or auto"),
    ],
    "square" => &[
        ("fill", "color, gradient, tiling, or none"),
        ("height", "auto, relative length, or fraction"),
        ("inset", "relative length or dictionary"),
        ("outset", "relative length or dictionary"),
        ("radius", "relative length or dictionary"),
        ("size", "length or auto"),
        ("stroke", "length, color, gradient, tiling, dictionary, stroke, none, or auto"),
        ("width", "relative length or auto"),
    ],
    "stack" => &[
        ("dir", "direction"),
        ("spacing", "relative length, fraction, or none"),
    ],
    "strike" => &[
        ("background", "boolean"),
        ("extent", "length"),
        ("offset", "length or auto"),
        ("stroke", "length, color, gradient, tiling, dictionary, stroke, or auto"),
    ],
    "strong" => &[
        ("delta", "integer"),
    ],
    "sub" => &[
        ("baseline", "length or auto"),
        ("size", "length or auto"),
        ("typographic", "boolean"),
    ],
    "super" => &[
        ("baseline", "length or auto"),
        ("size", "length or auto"),
        ("typographic", "boolean"),
    ],
    "table" => &[
        ("align", "alignment, auto, array, or function"),
        ("column-gutter", "auto, relative length, fraction, integer, or array"),
        ("columns", "auto, relative length, fraction, integer, or array"),
        ("fill", "color, gradient, tiling, none, array, or function"),
        ("gutter", "auto, relative length, fraction, integer, or array"),
        ("inset", "relative length, dictionary, array, or function"),
        ("numbering", "string or none"),
        ("row-gutter", "auto, relative length, fraction, integer, or array"),
        ("rows", "auto, relative length, fraction, integer, or array"),
        ("stroke", "length, color, gradient, tiling, dictionary, stroke, none, array, or function"),
    ],
    "terms" => &[
        ("hanging-indent", "length"),
        ("indent", "length"),
        ("separator", "content"),
        ("spacing", "length or auto"),
        ("tight", "boolean"),
    ],
    "underline" => &[
        ("background", "boolean"),
        ("evade", "boolean"),
        ("extent", "length"),
        ("offset", "length or auto"),
        ("stroke", "length, color, gradient, tiling, dictionary, stroke, or auto"),
    ],
    "v" => &[
        ("weak", "boolean"),
    ],
    _ => return None,
    })
}

// ── Get rules ────────────────────────────────────────────────────────────

/// The key under which get rules record and read an element.
pub(in crate::compiler::eval) fn get_key(element: &'static str) -> &'static str {
    match element {
        "root" => "math.root",
        other => other,
    }
}

/// Whether `element.field` is a get rule.
pub(in crate::compiler::eval) fn readable(element: &str, field: &str) -> bool {
    default_source(element, field).is_some()
}

fn default_source(element: &str, field: &str) -> Option<&'static str> {
    DEFAULTS
        .iter()
        .find(|(known, name, _)| *known == element && *name == field)
        .map(|(_, _, source)| *source)
}

/// The declarations a set rule records for get rules.
pub(in crate::compiler::eval) fn declarations(
    element: &'static str,
    args: &Args,
) -> Vec<(EcoString, Value)> {
    let element = get_key(element);
    let key = |field: &str| EcoString::from(format!("{element}.{field}"));
    let named = |field: &str| args.named.iter().any(|(name, _)| name.as_str() == field);
    let mut out = Vec::new();
    for arg in args.occurrence_sequence() {
        match (element, arg.name.as_deref(), &arg.value) {
            ("block", Some("spacing"), value) => {
                for side in ["above", "below"] {
                    if !named(side) {
                        out.push((key(side), value.clone()));
                    }
                }
            }
            ("page", Some("paper") | None, Value::Str(name)) => {
                if let Some(paper) =
                    crate::entities::page_geometry::Paper::from_name(name)
                {
                    out.push((key("width"), Value::Length(Length::pt(paper.width_pt()))));
                    out.push((
                        key("height"),
                        Value::Length(Length::pt(paper.height_pt())),
                    ));
                }
            }
            (_, Some(name), value) => out.push((key(name), value.clone())),
            (
                "text",
                None,
                value @ (Value::Color(_) | Value::Gradient(_) | Value::Tiling(_)),
            ) => {
                out.push((key("fill"), value.clone()));
            }
            ("text", None, value @ Value::Length(_)) => {
                out.push((key("size"), value.clone()))
            }
            ("rotate", None, value) => out.push((key("angle"), value.clone())),
            ("scale", None, value) => {
                out.push((key("x"), value.clone()));
                out.push((key("y"), value.clone()));
            }
            (_, None, _) => {}
        }
    }
    out
}

/// The value of a get rule: the recorded declarations folded over the default.
pub(in crate::compiler::eval) fn get(
    element: &str,
    field: &str,
    ctx: &mut crate::compiler::eval::EvalContext,
    engine: &mut crate::compiler::eval::Engine<'_>,
) -> Option<SourceResult<Value>> {
    let source = default_source(element, field)?;
    let declared: Vec<Value> = engine
        .styles
        .declared_values(&format!("{element}.{field}"))
        .into_iter()
        .cloned()
        .collect();
    if let ("text", "fill", Some(paint)) = (element, field, engine.styles.fill()) {
        return Some(Ok(match paint {
            crate::entities::paint::Paint::Solid(color) => Value::Color(color),
            crate::entities::paint::Paint::Gradient(gradient) => {
                Value::Gradient(gradient)
            }
            crate::entities::paint::Paint::Tiling(tiling) => {
                Value::Tiling(std::sync::Arc::new(tiling))
            }
        }));
    }
    let world = engine.world;
    let inputs = world.inputs();
    let (_, seed) = crate::compiler::eval::stdlib_snapshot::resolve(
        &ctx.stdlib_snapshot,
        &inputs,
        ctx.features,
    );
    let global = seed
        .map(|seed| seed.global())
        .unwrap_or_else(|| world.library().global.clone());
    let standard = crate::entities::world_types::Library::with_global(global);
    let mut library = crate::compiler::eval::Scopes::new(Some(&standard));
    let mut default = || {
        let args = Args::positional(vec![Value::Str(source.into())]);
        let file = engine.current_file;
        crate::compiler::stdlib::native_eval(
            ctx,
            &args,
            world,
            file,
            &mut library,
            engine,
        )
    };
    Some(match read_kind(element, field) {
        _ if declared.is_empty() => default(),
        ReadKind::Plain => Ok(declared
            .last()
            .map(|v| plain(element, field, v))
            .unwrap_or(Value::None)),
        ReadKind::Rel => Ok(declared.last().map(relative).unwrap_or(Value::None)),
        ReadKind::Sides(margin) => default().map(|d| fold_sides(&declared, margin, d)),
        ReadKind::Corners => default().map(|d| fold_corners(&declared, d)),
        ReadKind::StrokeSides => {
            default().map(|d| fold_stroke_sides(element, &declared, d))
        }
        ReadKind::Stroke => Ok(fold_strokes(element, &declared)),
        ReadKind::Baseline => Ok(fold_dicts(declared.iter().map(baseline))),
        ReadKind::FirstLineIndent => Ok(first_line_indent(&declared)),
        ReadKind::MergeDict => default().map(|d| merge_into(d, declared.iter().cloned())),
        ReadKind::Variations => Ok(fold_dicts(declared.iter().map(variations))),
        ReadKind::Features => Ok(fold_dicts(declared.iter().map(features))),
        ReadKind::Font => Ok(declared.last().map(font).unwrap_or(Value::None)),
        ReadKind::Weight => Ok(declared.last().map(weight).unwrap_or(Value::None)),
        ReadKind::Absolute => Ok(declared.last().map(absolute).unwrap_or(Value::None)),
    })
}

enum ReadKind {
    Plain,
    Rel,
    Sides(bool),
    Corners,
    StrokeSides,
    Stroke,
    Baseline,
    FirstLineIndent,
    MergeDict,
    Variations,
    Features,
    Font,
    Weight,
    Absolute,
}

fn read_kind(element: &str, field: &str) -> ReadKind {
    const BOXES: &[&str] = &["block", "box", "rect", "square"];
    const SHAPES: &[&str] =
        &["block", "box", "rect", "square", "circle", "ellipse", "table", "grid"];
    const STROKES: &[&str] = &[
        "line",
        "circle",
        "ellipse",
        "polygon",
        "curve",
        "grid.hline",
        "grid.vline",
        "math.cancel",
        "text",
        "highlight",
        "underline",
        "overline",
        "strike",
    ];
    match (element, field) {
        ("box", "baseline") => ReadKind::Baseline,
        ("par", "first-line-indent") => ReadKind::FirstLineIndent,
        ("text", "costs") => ReadKind::MergeDict,
        ("text", "variations") => ReadKind::Variations,
        ("text", "features") => ReadKind::Features,
        ("text", "font") => ReadKind::Font,
        ("text", "weight") => ReadKind::Weight,
        ("page", "width" | "height") => ReadKind::Absolute,
        ("block", "above" | "below") => ReadKind::Plain,
        ("page", "margin") => ReadKind::Sides(true),
        ("text", "spacing") | ("page", "header-ascent" | "footer-descent") => {
            ReadKind::Rel
        }
        (_, "inset" | "outset") if SHAPES.contains(&element) => ReadKind::Sides(false),
        (_, "radius") if BOXES.contains(&element) => ReadKind::Corners,
        (_, "stroke") if BOXES.contains(&element) => ReadKind::StrokeSides,
        (_, "stroke") if STROKES.contains(&element) => ReadKind::Stroke,
        _ => {
            let relative = properties(element)
                .and_then(|schema| schema.iter().find(|(name, _)| *name == field))
                .is_some_and(|(_, types)| admits_type_name(types, "relative length"));
            if relative {
                ReadKind::Rel
            } else {
                ReadKind::Plain
            }
        }
    }
}

/// A length or ratio read as a relative length.
fn relative(value: &Value) -> Value {
    match value {
        Value::Length(length) => Value::Relative(Rel { rel: 0.0, abs: *length }),
        Value::Ratio(ratio) => Value::Relative(Rel { rel: ratio.0, abs: Length::ZERO }),
        other => other.clone(),
    }
}

/// One value per side; a dictionary sets the sides it names.
fn fold_sides(declared: &[Value], margin: bool, default: Value) -> Value {
    let names: &[&str] = if margin {
        &["left", "top", "right", "bottom", "inside", "outside"]
    } else {
        &["left", "top", "right", "bottom"]
    };
    let mut slots: Vec<Option<Value>> = vec![None; names.len()];
    let mut raw = None;
    for value in declared {
        match value {
            Value::Dict(dict) => {
                raw = None;
                let groups: [(&str, &[usize]); 4] =
                    [("rest", &[0, 1, 2, 3]), ("x", &[0, 2]), ("y", &[1, 3]), ("", &[])];
                for (group, sides) in groups {
                    if let Some(v) = dict.get(group) {
                        for side in sides {
                            slots[*side] = Some(relative(v));
                        }
                    }
                }
                for (index, name) in names.iter().enumerate() {
                    if let Some(v) = dict.get(*name) {
                        slots[index] = Some(relative(v));
                    }
                }
            }
            Value::Length(_)
            | Value::Ratio(_)
            | Value::Relative(_)
            | Value::None
            | Value::Auto => {
                raw = None;
                slots = vec![None; names.len()];
                for slot in slots.iter_mut().take(4) {
                    *slot = Some(relative(value));
                }
            }
            other => raw = Some(other.clone()),
        }
    }
    raw.unwrap_or_else(|| collect_slots(names, &slots, default))
}

fn collect_slots(names: &[&str], slots: &[Option<Value>], default: Value) -> Value {
    let first = slots.first().cloned().flatten();
    let uniform = slots.iter().take(4).all(|slot| slot.is_some() && *slot == slots[0])
        && slots.iter().skip(4).all(Option::is_none);
    if uniform {
        return first.unwrap_or(default);
    }
    if slots.iter().all(Option::is_none) {
        return default;
    }
    let mut dict = Dict::default();
    for (name, slot) in names.iter().zip(slots) {
        if let Some(value) = slot {
            dict.insert((*name).into(), value.clone());
        }
    }
    Value::Dict(dict)
}

/// One value per corner; a side sets its two corners.
fn fold_corners(declared: &[Value], default: Value) -> Value {
    const NAMES: [&str; 4] = ["top-left", "top-right", "bottom-right", "bottom-left"];
    let mut slots: Vec<Option<Value>> = vec![None; 4];
    for value in declared {
        match value {
            Value::Dict(dict) => {
                let groups: [(&str, &[usize]); 5] = [
                    ("rest", &[0, 1, 2, 3]),
                    ("top", &[0, 1]),
                    ("bottom", &[2, 3]),
                    ("left", &[0, 3]),
                    ("right", &[1, 2]),
                ];
                for (group, corners) in groups {
                    if let Some(v) = dict.get(group) {
                        for corner in corners {
                            slots[*corner] = Some(relative(v));
                        }
                    }
                }
                for (index, name) in NAMES.iter().enumerate() {
                    if let Some(v) = dict.get(*name) {
                        slots[index] = Some(relative(v));
                    }
                }
            }
            other => slots = vec![Some(relative(other)); 4],
        }
    }
    collect_slots(&NAMES, &slots, default)
}

/// A paint, thickness or stroke dictionary read as a stroke.
fn stroke(element: &str, value: &Value) -> Value {
    match value {
        Value::None | Value::Auto | Value::Stroke(_) => value.clone(),
        other => crate::compiler::stdlib::specified_stroke(other, element)
            .map(|stroke| Value::Stroke(std::sync::Arc::new(stroke)))
            .unwrap_or_else(|_| other.clone()),
    }
}

/// A newer stroke keeps the fields an older one specified and it did not.
fn fold_stroke(older: Option<&Value>, newer: Value) -> Value {
    match (older, newer) {
        (Some(Value::Stroke(base)), Value::Stroke(top)) => {
            Value::Stroke(std::sync::Arc::new(
                crate::entities::elements::table_cell::TableCellProperties::fold_stroke(
                    &top,
                    Some(base),
                ),
            ))
        }
        (_, newer) => newer,
    }
}

fn fold_strokes(element: &str, declared: &[Value]) -> Value {
    declared
        .iter()
        .fold(None, |acc: Option<Value>, value| {
            Some(fold_stroke(acc.as_ref(), stroke(element, value)))
        })
        .unwrap_or(Value::None)
}

fn fold_stroke_sides(element: &str, declared: &[Value], default: Value) -> Value {
    const NAMES: [&str; 4] = ["left", "top", "right", "bottom"];
    let mut slots: Vec<Option<Value>> = vec![None; 4];
    let set = |slots: &mut Vec<Option<Value>>, index: usize, value: &Value| {
        let value = fold_stroke(slots[index].as_ref(), stroke(element, value));
        slots[index] = Some(value);
    };
    for value in declared {
        match value {
            Value::Dict(dict) if !is_stroke_dict(dict) => {
                let groups: [(&str, &[usize]); 3] =
                    [("rest", &[0, 1, 2, 3]), ("x", &[0, 2]), ("y", &[1, 3])];
                for (group, sides) in groups {
                    if let Some(v) = dict.get(group) {
                        for side in sides {
                            set(&mut slots, *side, v);
                        }
                    }
                }
                for (index, name) in NAMES.iter().enumerate() {
                    if let Some(v) = dict.get(*name) {
                        set(&mut slots, index, v);
                    }
                }
            }
            other => {
                for index in 0..4 {
                    set(&mut slots, index, other);
                }
            }
        }
    }
    collect_slots(&NAMES, &slots, default)
}

fn is_stroke_dict(dict: &Dict) -> bool {
    dict.keys().any(|key| {
        matches!(
            key.as_str(),
            "paint" | "thickness" | "cap" | "join" | "dash" | "miter-limit"
        )
    })
}

fn baseline(value: &Value) -> Value {
    let mut dict = Dict::default();
    match value {
        Value::Dict(given) => return Value::Dict(given.clone()),
        Value::Align(_) | Value::Auto => {
            dict.insert("at".into(), value.clone());
        }
        other => {
            dict.insert("shift".into(), relative(other));
        }
    }
    Value::Dict(dict)
}

/// A length gives the amount; a dictionary gives the keys it names.
fn first_line_indent(declared: &[Value]) -> Value {
    let mut amount = Value::Length(Length::ZERO);
    let mut all = Value::Bool(false);
    for value in declared {
        match value {
            Value::Dict(given) => {
                if let Some(v) = given.get("amount") {
                    amount = v.clone();
                }
                if let Some(v) = given.get("all") {
                    all = v.clone();
                }
            }
            other => amount = other.clone(),
        }
    }
    let mut dict = Dict::default();
    dict.insert("amount".into(), amount);
    dict.insert("all".into(), all);
    Value::Dict(dict)
}

/// A value read as given, cast where the field's type requires it.
fn plain(element: &str, field: &str, value: &Value) -> Value {
    let types = properties(element)
        .and_then(|schema| schema.iter().find(|(name, _)| *name == field))
        .map(|(_, types)| *types)
        .unwrap_or("");
    let Value::Str(text) = value else { return value.clone() };
    let listed = element == "document" && matches!(field, "author" | "keywords");
    let content =
        admits_type_name(types, "content") && !admits_type_name(types, "string");
    if listed {
        Value::Array(vec![value.clone()])
    } else if content {
        Value::Content(crate::entities::content::Content::text(text.as_str()))
    } else {
        value.clone()
    }
}

fn fold_dicts(values: impl Iterator<Item = Value>) -> Value {
    merge_into(Value::Dict(Default::default()), values)
}

fn merge_into(base: Value, values: impl Iterator<Item = Value>) -> Value {
    let Value::Dict(mut out) = base else { return base };
    for value in values {
        if let Value::Dict(dict) = value {
            for (key, v) in dict {
                out.insert(key, v);
            }
        }
    }
    Value::Dict(out)
}

fn variations(value: &Value) -> Value {
    let Value::Dict(dict) = value else { return value.clone() };
    Value::Dict(
        dict.iter()
            .map(|(key, v)| {
                let v = match v {
                    Value::Int(n) => Value::Float(*n as f64),
                    other => other.clone(),
                };
                (key.clone(), v)
            })
            .collect(),
    )
}

fn features(value: &Value) -> Value {
    match value {
        Value::Array(items) => Value::Dict(
            items
                .iter()
                .filter_map(|item| match item {
                    Value::Str(name) => Some((name.clone(), Value::Int(1))),
                    _ => None,
                })
                .collect(),
        ),
        other => other.clone(),
    }
}

fn font(value: &Value) -> Value {
    let lower = |item: &Value| match item {
        Value::Str(name) => Value::Str(name.to_lowercase()),
        Value::Dict(dict) => {
            let Some(Value::Str(name)) = dict.get("name") else {
                return item.clone();
            };
            let Some(covers) = dict.get("covers") else {
                return Value::Str(name.to_lowercase());
            };
            let mut family = dict.clone();
            family.clear();
            family.insert("name".into(), Value::Str(name.to_lowercase()));
            family.insert("covers".into(), covers.clone());
            Value::Dict(family)
        }
        other => other.clone(),
    };
    match value {
        Value::Array(items) => Value::Array(items.iter().map(lower).collect()),
        other => lower(other),
    }
}

fn weight(value: &Value) -> Value {
    const NAMES: [(i64, &str); 9] = [
        (100, "thin"),
        (200, "extralight"),
        (300, "light"),
        (400, "regular"),
        (500, "medium"),
        (600, "semibold"),
        (700, "bold"),
        (800, "extrabold"),
        (900, "black"),
    ];
    match value {
        Value::Int(n) => NAMES
            .iter()
            .find(|(known, _)| known == n)
            .map(|(_, name)| Value::Str((*name).into()))
            .unwrap_or_else(|| value.clone()),
        other => other.clone(),
    }
}

fn absolute(value: &Value) -> Value {
    match value {
        Value::Length(length) => Value::Length(Length::pt(length.abs.to_pt())),
        other => other.clone(),
    }
}

/// Defaults of every get rule, as language source, measured against the pinned vanilla.
#[rustfmt::skip]
const DEFAULTS: &[(&str, &str, &str)] = &[
    ("bibliography", "full", r#"false"#),
    ("bibliography", "group", r#"auto"#),
    ("bibliography", "style", r#""ieee""#),
    ("bibliography", "target", r#"auto"#),
    ("bibliography", "title", r#"auto"#),
    ("block", "above", r#"auto"#),
    ("block", "below", r#"auto"#),
    ("block", "breakable", r#"true"#),
    ("block", "clip", r#"false"#),
    ("block", "fill", r#"none"#),
    ("block", "height", r#"auto"#),
    ("block", "inset", r#"(:)"#),
    ("block", "outset", r#"(:)"#),
    ("block", "radius", r#"(:)"#),
    ("block", "sticky", r#"false"#),
    ("block", "stroke", r#"(:)"#),
    ("block", "width", r#"auto"#),
    ("box", "baseline", r#"(at: auto, shift: 0% + 0pt)"#),
    ("box", "clip", r#"false"#),
    ("box", "fill", r#"none"#),
    ("box", "height", r#"auto"#),
    ("box", "inset", r#"(:)"#),
    ("box", "outset", r#"(:)"#),
    ("box", "radius", r#"(:)"#),
    ("box", "stroke", r#"(:)"#),
    ("box", "width", r#"auto"#),
    ("circle", "fill", r#"none"#),
    ("circle", "height", r#"auto"#),
    ("circle", "inset", r#"0% + 5pt"#),
    ("circle", "outset", r#"(:)"#),
    ("circle", "stroke", r#"auto"#),
    ("circle", "width", r#"auto"#),
    ("cite", "form", r#""normal""#),
    ("cite", "style", r#"auto"#),
    ("cite", "supplement", r#"none"#),
    ("colbreak", "weak", r#"false"#),
    ("columns", "balanced", r#"false"#),
    ("columns", "gutter", r#"4% + 0pt"#),
    ("columns", "separator", r#"none"#),
    ("curve", "fill", r#"none"#),
    ("curve", "fill-rule", r#""non-zero""#),
    ("curve", "stroke", r#"auto"#),
    ("curve.close", "mode", r#""smooth""#),
    ("curve.cubic", "relative", r#"false"#),
    ("curve.quad", "relative", r#"false"#),
    ("document", "author", r#"()"#),
    ("document", "date", r#"auto"#),
    ("document", "description", r#"none"#),
    ("document", "format", r#"auto"#),
    ("document", "keywords", r#"()"#),
    ("document", "title", r#"none"#),
    ("ellipse", "fill", r#"none"#),
    ("ellipse", "height", r#"auto"#),
    ("ellipse", "inset", r#"0% + 5pt"#),
    ("ellipse", "outset", r#"(:)"#),
    ("ellipse", "stroke", r#"auto"#),
    ("ellipse", "width", r#"auto"#),
    ("enum", "body-indent", r#"0.5em"#),
    ("enum", "full", r#"false"#),
    ("enum", "indent", r#"0pt"#),
    ("enum", "number-align", r#"end"#),
    ("enum", "numbering", r#""1.""#),
    ("enum", "reversed", r#"false"#),
    ("enum", "spacing", r#"auto"#),
    ("enum", "start", r#"auto"#),
    ("enum", "tight", r#"true"#),
    ("figure", "alt", r#"none"#),
    ("figure", "gap", r#"0.65em"#),
    ("figure", "kind", r#"auto"#),
    ("figure", "numbering", r#""1""#),
    ("figure", "outlined", r#"true"#),
    ("figure", "placement", r#"none"#),
    ("figure", "scope", r#""column""#),
    ("figure", "supplement", r#"auto"#),
    ("figure.caption", "position", r#"bottom"#),
    ("figure.caption", "separator", r#"auto"#),
    ("footnote", "numbering", r#""1""#),
    ("footnote.entry", "clearance", r#"1em"#),
    ("footnote.entry", "gap", r#"0.5em"#),
    ("footnote.entry", "indent", r#"1em"#),
    ("footnote.entry", "separator", r#"line(length: 30% + 0pt, stroke: 0.05em)"#),
    ("grid", "align", r#"auto"#),
    ("grid", "column-gutter", r#"()"#),
    ("grid", "columns", r#"()"#),
    ("grid", "fill", r#"none"#),
    ("grid", "inset", r#"(:)"#),
    ("grid", "row-gutter", r#"()"#),
    ("grid", "rows", r#"()"#),
    ("grid", "stroke", r#"(:)"#),
    ("grid.cell", "align", r#"auto"#),
    ("grid.cell", "breakable", r#"auto"#),
    ("grid.cell", "colspan", r#"1"#),
    ("grid.cell", "fill", r#"auto"#),
    ("grid.cell", "inset", r#"auto"#),
    ("grid.cell", "rowspan", r#"1"#),
    ("grid.cell", "stroke", r#"(:)"#),
    ("grid.cell", "x", r#"auto"#),
    ("grid.cell", "y", r#"auto"#),
    ("grid.footer", "repeat", r#"true"#),
    ("grid.header", "level", r#"1"#),
    ("grid.header", "repeat", r#"true"#),
    ("grid.hline", "end", r#"none"#),
    ("grid.hline", "position", r#"top"#),
    ("grid.hline", "start", r#"0"#),
    ("grid.hline", "stroke", r#"stroke()"#),
    ("grid.hline", "y", r#"auto"#),
    ("grid.vline", "end", r#"none"#),
    ("grid.vline", "position", r#"start"#),
    ("grid.vline", "start", r#"0"#),
    ("grid.vline", "stroke", r#"stroke()"#),
    ("grid.vline", "x", r#"auto"#),
    ("h", "weak", r#"false"#),
    ("heading", "bookmarked", r#"auto"#),
    ("heading", "depth", r#"1"#),
    ("heading", "hanging-indent", r#"auto"#),
    ("heading", "level", r#"auto"#),
    ("heading", "numbering", r#"none"#),
    ("heading", "offset", r#"0"#),
    ("heading", "outlined", r#"true"#),
    ("heading", "supplement", r#"auto"#),
    ("highlight", "bottom-edge", r#""descender""#),
    ("highlight", "extent", r#"0pt"#),
    ("highlight", "fill", r##"rgb("#fffd11a1")"##),
    ("highlight", "radius", r#"(:)"#),
    ("highlight", "stroke", r#"(:)"#),
    ("highlight", "top-edge", r#""ascender""#),
    ("image", "alt", r#"none"#),
    ("image", "fit", r#""cover""#),
    ("image", "format", r#"auto"#),
    ("image", "height", r#"auto"#),
    ("image", "icc", r#"auto"#),
    ("image", "page", r#"1"#),
    ("image", "scaling", r#"auto"#),
    ("image", "width", r#"auto"#),
    ("line", "angle", r#"0deg"#),
    ("line", "end", r#"none"#),
    ("line", "length", r#"0% + 30pt"#),
    ("line", "start", r#"(0% + 0pt, 0% + 0pt)"#),
    ("line", "stroke", r#"stroke()"#),
    ("linebreak", "justify", r#"false"#),
    ("list", "body-indent", r#"0.5em"#),
    ("list", "indent", r#"0pt"#),
    ("list", "marker", r#"([•], [‣], [–])"#),
    ("list", "marker-align", r#"end"#),
    ("list", "spacing", r#"auto"#),
    ("list", "tight", r#"true"#),
    ("math.accent", "dotless", r#"true"#),
    ("math.accent", "size", r#"100% + 0pt"#),
    ("math.attach", "b", r#"none"#),
    ("math.attach", "bl", r#"none"#),
    ("math.attach", "br", r#"none"#),
    ("math.attach", "t", r#"none"#),
    ("math.attach", "tl", r#"none"#),
    ("math.attach", "tr", r#"none"#),
    ("math.cancel", "angle", r#"auto"#),
    ("math.cancel", "background", r#"false"#),
    ("math.cancel", "cross", r#"false"#),
    ("math.cancel", "inverted", r#"false"#),
    ("math.cancel", "length", r#"100% + 0.3em"#),
    ("math.cancel", "stroke", r#"stroke(0.05em)"#),
    ("math.cases", "delim", r#"("{", "}")"#),
    ("math.cases", "gap", r#"0% + 0.2em"#),
    ("math.cases", "reverse", r#"false"#),
    ("math.equation", "alt", r#"none"#),
    ("math.equation", "block", r#"false"#),
    ("math.equation", "number-align", r#"end + horizon"#),
    ("math.equation", "numbering", r#"none"#),
    ("math.equation", "supplement", r#"auto"#),
    ("math.frac", "style", r#""vertical""#),
    ("math.limits", "inline", r#"true"#),
    ("math.lr", "size", r#"100% + 0pt"#),
    ("math.mat", "align", r#"center"#),
    ("math.mat", "augment", r#"none"#),
    ("math.mat", "column-gap", r#"0% + 0.5em"#),
    ("math.mat", "delim", r#"("(", ")")"#),
    ("math.mat", "row-gap", r#"0% + 0.2em"#),
    ("math.op", "limits", r#"false"#),
    ("math.root", "index", r#"none"#),
    ("math.stretch", "size", r#"100% + 0pt"#),
    ("math.vec", "align", r#"center"#),
    ("math.vec", "delim", r#"("(", ")")"#),
    ("math.vec", "gap", r#"0% + 0.2em"#),
    ("move", "dx", r#"0% + 0pt"#),
    ("move", "dy", r#"0% + 0pt"#),
    ("outline", "depth", r#"none"#),
    ("outline", "indent", r#"auto"#),
    ("outline", "target", r#"selector(heading)"#),
    ("outline", "title", r#"auto"#),
    ("outline.entry", "fill", r#"repeat([.], gap: 0.15em)"#),
    ("overline", "background", r#"false"#),
    ("overline", "evade", r#"true"#),
    ("overline", "extent", r#"0pt"#),
    ("overline", "offset", r#"auto"#),
    ("overline", "stroke", r#"auto"#),
    ("pad", "bottom", r#"0% + 0pt"#),
    ("pad", "left", r#"0% + 0pt"#),
    ("pad", "right", r#"0% + 0pt"#),
    ("pad", "top", r#"0% + 0pt"#),
    ("page", "background", r#"none"#),
    ("page", "binding", r#"auto"#),
    ("page", "bleed", r#"(:)"#),
    ("page", "columns", r#"1"#),
    ("page", "fill", r#"auto"#),
    ("page", "flipped", r#"false"#),
    ("page", "footer", r#"auto"#),
    ("page", "footer-descent", r#"30% + 0pt"#),
    ("page", "foreground", r#"none"#),
    ("page", "header", r#"auto"#),
    ("page", "header-ascent", r#"30% + 0pt"#),
    ("page", "height", r#"841.89pt"#),
    ("page", "margin", r#"auto"#),
    ("page", "number-align", r#"center + bottom"#),
    ("page", "numbering", r#"none"#),
    ("page", "supplement", r#"auto"#),
    ("page", "width", r#"595.28pt"#),
    ("pagebreak", "to", r#"none"#),
    ("pagebreak", "weak", r#"false"#),
    ("par", "first-line-indent", r#"(amount: 0pt, all: false)"#),
    ("par", "hanging-indent", r#"0pt"#),
    ("par", "justification-limits", r#"(spacing: (min: 66.67% + 0pt, max: 150% + 0pt), tracking: (min: 0pt, max: 0pt))"#),
    ("par", "justify", r#"false"#),
    ("par", "leading", r#"0.65em"#),
    ("par", "linebreaks", r#"auto"#),
    ("par", "spacing", r#"1.2em"#),
    ("par.line", "number-align", r#"auto"#),
    ("par.line", "number-clearance", r#"auto"#),
    ("par.line", "number-margin", r#"start"#),
    ("par.line", "numbering", r#"none"#),
    ("par.line", "numbering-scope", r#""document""#),
    ("pdf.artifact", "kind", r#""other""#),
    ("place", "clearance", r#"1.5em"#),
    ("place", "dx", r#"0% + 0pt"#),
    ("place", "dy", r#"0% + 0pt"#),
    ("place", "float", r#"false"#),
    ("place", "scope", r#""column""#),
    ("polygon", "fill", r#"none"#),
    ("polygon", "fill-rule", r#""non-zero""#),
    ("polygon", "stroke", r#"auto"#),
    ("quote", "attribution", r#"none"#),
    ("quote", "block", r#"false"#),
    ("quote", "quotes", r#"auto"#),
    ("raw", "align", r#"start"#),
    ("raw", "block", r#"false"#),
    ("raw", "lang", r#"none"#),
    ("raw", "syntaxes", r#"()"#),
    ("raw", "tab-size", r#"2"#),
    ("raw", "theme", r#"auto"#),
    ("rect", "fill", r#"none"#),
    ("rect", "height", r#"auto"#),
    ("rect", "inset", r#"0% + 5pt"#),
    ("rect", "outset", r#"(:)"#),
    ("rect", "radius", r#"(:)"#),
    ("rect", "stroke", r#"auto"#),
    ("rect", "width", r#"auto"#),
    ("ref", "form", r#""normal""#),
    ("ref", "supplement", r#"auto"#),
    ("repeat", "gap", r#"0pt"#),
    ("repeat", "justify", r#"true"#),
    ("rotate", "origin", r#"center + horizon"#),
    ("rotate", "reflow", r#"false"#),
    ("scale", "origin", r#"center + horizon"#),
    ("scale", "reflow", r#"false"#),
    ("scale", "x", r#"100%"#),
    ("scale", "y", r#"100%"#),
    ("skew", "ax", r#"0deg"#),
    ("skew", "ay", r#"0deg"#),
    ("skew", "origin", r#"center + horizon"#),
    ("skew", "reflow", r#"false"#),
    ("smallcaps", "all", r#"false"#),
    ("smartquote", "alternative", r#"false"#),
    ("smartquote", "double", r#"true"#),
    ("smartquote", "enabled", r#"true"#),
    ("smartquote", "quotes", r#"auto"#),
    ("square", "fill", r#"none"#),
    ("square", "height", r#"auto"#),
    ("square", "inset", r#"0% + 5pt"#),
    ("square", "outset", r#"(:)"#),
    ("square", "radius", r#"(:)"#),
    ("square", "stroke", r#"auto"#),
    ("square", "width", r#"auto"#),
    ("stack", "dir", r#"ttb"#),
    ("stack", "spacing", r#"none"#),
    ("strike", "background", r#"false"#),
    ("strike", "extent", r#"0pt"#),
    ("strike", "offset", r#"auto"#),
    ("strike", "stroke", r#"auto"#),
    ("strong", "delta", r#"300"#),
    ("sub", "baseline", r#"auto"#),
    ("sub", "size", r#"auto"#),
    ("sub", "typographic", r#"true"#),
    ("super", "baseline", r#"auto"#),
    ("super", "size", r#"auto"#),
    ("super", "typographic", r#"true"#),
    ("table", "align", r#"auto"#),
    ("table", "column-gutter", r#"()"#),
    ("table", "columns", r#"()"#),
    ("table", "fill", r#"none"#),
    ("table", "inset", r#"0% + 5pt"#),
    ("table", "row-gutter", r#"()"#),
    ("table", "rows", r#"()"#),
    ("table", "stroke", r#"stroke()"#),
    ("terms", "hanging-indent", r#"2em"#),
    ("terms", "indent", r#"0pt"#),
    ("terms", "separator", r#"h(0.6em, weak: true)"#),
    ("terms", "spacing", r#"auto"#),
    ("terms", "tight", r#"true"#),
    ("text", "alternates", r#"0"#),
    ("text", "baseline", r#"0pt"#),
    ("text", "bottom-edge", r#""baseline""#),
    ("text", "cjk-latin-spacing", r#"auto"#),
    ("text", "costs", r#"(hyphenation: 100%, runt: 100%, widow: 100%, orphan: 100%)"#),
    ("text", "dir", r#"auto"#),
    ("text", "discretionary-ligatures", r#"false"#),
    ("text", "fallback", r#"true"#),
    ("text", "features", r#"(:)"#),
    ("text", "fill", r#"luma(0%)"#),
    ("text", "font", r#""libertinus serif""#),
    ("text", "fractions", r#"false"#),
    ("text", "historical-ligatures", r#"false"#),
    ("text", "hyphenate", r#"auto"#),
    ("text", "kerning", r#"true"#),
    ("text", "lang", r#""en""#),
    ("text", "ligatures", r#"true"#),
    ("text", "number-type", r#"auto"#),
    ("text", "number-width", r#"auto"#),
    ("text", "overhang", r#"true"#),
    ("text", "region", r#"none"#),
    ("text", "script", r#"auto"#),
    ("text", "size", r#"11pt"#),
    ("text", "slashed-zero", r#"false"#),
    ("text", "spacing", r#"100% + 0pt"#),
    ("text", "stretch", r#"100%"#),
    ("text", "stroke", r#"none"#),
    ("text", "style", r#""normal""#),
    ("text", "stylistic-set", r#"()"#),
    ("text", "top-edge", r#""cap-height""#),
    ("text", "tracking", r#"0pt"#),
    ("text", "variations", r#"(:)"#),
    ("text", "weight", r#""regular""#),
    ("underline", "background", r#"false"#),
    ("underline", "evade", r#"true"#),
    ("underline", "extent", r#"0pt"#),
    ("underline", "offset", r#"auto"#),
    ("underline", "stroke", r#"auto"#),
    ("v", "weak", r#"false"#),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entities::span::Span;

    fn named(name: &str, value: Value) -> Args {
        Args::from_occurrences(
            Span::detached(),
            vec![ArgOccurrence {
                name: Some(name.into()),
                value,
                span: Span::detached(),
                value_span: Span::detached(),
            }],
        )
    }

    fn message(element: &str, args: &Args) -> String {
        check(element, args).unwrap_err()[0].described()
    }

    #[test]
    fn font_families_read_back_in_lower_case() {
        let family = |name: &str, covers: Option<Value>| {
            let mut dict = indexmap::IndexMap::<
                ecow::EcoString,
                Value,
                rustc_hash::FxBuildHasher,
            >::default();
            dict.insert("name".into(), Value::Str(name.into()));
            if let Some(covers) = covers {
                dict.insert("covers".into(), covers);
            }
            Value::Dict(dict)
        };
        let covers = Value::Str("latin-in-cjk".into());
        assert_eq!(
            font(&family("Ubuntu", Some(covers.clone()))),
            family("ubuntu", Some(covers))
        );
        assert_eq!(
            font(&Value::Array(vec![family("A", None), Value::Str("IBM Plex".into())])),
            Value::Array(vec![Value::Str("a".into()), Value::Str("ibm plex".into())])
        );
    }

    #[test]
    fn names_positionals_and_unlisted_elements() {
        assert_eq!(
            message("table", &named("nao", Value::None)),
            "UnexpectedNamedArgument(nao)"
        );
        let positional = Args::positional(vec![Value::Int(1)]);
        assert_eq!(message("table", &positional), "UnexpectedArgument");
        assert!(check("columns", &positional).is_ok());
        assert!(check("elemento-desconhecido", &positional).is_ok());
    }

    #[test]
    fn place_admits_one_alignment_or_auto_positional() {
        use crate::entities::layout_types::{Align2D, VAlign};
        let top = Value::Align(Align2D { h: None, v: Some(VAlign::Top) });
        assert!(check("place", &Args::positional(vec![Value::Auto])).is_ok());
        assert!(check("place", &Args::positional(vec![top.clone()])).is_ok());
        assert_eq!(
            message("place", &Args::positional(vec![Value::Int(1)])),
            "UnexpectedArgument"
        );
        assert_eq!(
            message("place", &Args::positional(vec![top.clone(), top])),
            "UnexpectedArgument"
        );
    }

    #[test]
    fn types_and_literals() {
        for (element, name, value) in [
            ("block", "breakable", Value::Bool(true)),
            ("block", "above", Value::Auto),
            ("image", "fit", Value::Str("cover".into())),
            ("image", "format", Value::Auto),
            ("outline", "title", Value::None),
            ("raw", "lang", Value::Str("rust".into())),
        ] {
            assert!(check(element, &named(name, value)).is_ok(), "{element}.{name}");
        }
        assert_eq!(
            message("image", &named("fit", Value::Str("x".into()))),
            "Expected(\"cover\"|\"contain\"|\"stretch\")"
        );
        assert_eq!(
            message("image", &named("fit", Value::Int(1))),
            "ExpectedFound(\"cover\"|\"contain\"|\"stretch\", integer)"
        );
        assert_eq!(
            message("block", &named("above", Value::Str("x".into()))),
            "ExpectedFound(relative length|fraction|auto, string)"
        );
    }

    #[test]
    fn every_listed_type_is_known() {
        let names = [
            "alignment",
            "angle",
            "array",
            "auto",
            "boolean",
            "bytes",
            "color",
            "content",
            "datetime",
            "dictionary",
            "direction",
            "fraction",
            "function",
            "gradient",
            "integer",
            "label",
            "length",
            "location",
            "none",
            "path",
            "ratio",
            "relative length",
            "selector",
            "string",
            "stroke",
            "symbol",
            "tiling",
        ];
        for element in ["block", "table", "image", "outline", "quote", "math.mat"] {
            for (_, types) in properties(element).unwrap() {
                for ty in type_names(types) {
                    assert!(ty.starts_with('"') || names.contains(&ty), "{ty}");
                }
            }
        }
    }

    mod get_rules {
        use super::super::*;

        fn pt(v: f64) -> Value {
            Value::Length(Length::pt(v))
        }

        fn rel(v: f64) -> Value {
            Value::Relative(Rel { rel: 0.0, abs: Length::pt(v) })
        }

        #[test]
        fn sides_merge_and_collapse_like_the_language() {
            let empty = Value::Dict(Dict::default());
            assert_eq!(fold_sides(&[pt(5.0)], false, empty.clone()), rel(5.0));
            let mut left = Dict::default();
            left.insert("left".into(), pt(2.0));
            let Value::Dict(dict) =
                fold_sides(&[pt(5.0), Value::Dict(left)], false, empty.clone())
            else {
                panic!("sides read as a dictionary");
            };
            let keys: Vec<_> = dict.keys().map(|k| k.as_str()).collect();
            assert_eq!(keys, ["left", "top", "right", "bottom"]);
            assert_eq!(dict["left"], rel(2.0));
            assert_eq!(dict["top"], rel(5.0));
            let mut rest = Dict::default();
            rest.insert("rest".into(), pt(2.0));
            assert_eq!(fold_sides(&[Value::Dict(rest)], false, empty.clone()), rel(2.0));
            assert_eq!(fold_sides(&[], false, empty.clone()), empty);
        }

        #[test]
        fn corners_from_a_side_set_two_corners() {
            let mut top = Dict::default();
            top.insert("top".into(), pt(5.0));
            let Value::Dict(dict) = fold_corners(&[Value::Dict(top)], Value::None) else {
                panic!("corners read as a dictionary");
            };
            let keys: Vec<_> = dict.keys().map(|k| k.as_str()).collect();
            assert_eq!(keys, ["top-left", "top-right"]);
        }

        #[test]
        fn declarations_follow_the_language_shorthands() {
            let mut args = Args::positional(vec![]);
            args.named.insert("spacing".into(), pt(3.0));
            args.named.insert("below".into(), pt(1.0));
            let keys: Vec<_> =
                declarations("block", &args).into_iter().map(|(k, _)| k).collect();
            assert_eq!(keys, ["block.above", "block.below"]);
            let paper =
                declarations("page", &Args::positional(vec![Value::Str("a5".into())]));
            assert_eq!(paper.len(), 2);
            assert_eq!(get_key("root"), "math.root");
        }

        #[test]
        fn text_values_read_in_the_language_form() {
            assert_eq!(weight(&Value::Int(500)), Value::Str("medium".into()));
            assert_eq!(
                font(&Value::Str("New Computer Modern".into())),
                Value::Str("new computer modern".into())
            );
            assert!(readable("text", "costs"));
            assert!(!readable("block", "spacing"));
            assert!(!readable("heading", "body"));
        }
    }
}

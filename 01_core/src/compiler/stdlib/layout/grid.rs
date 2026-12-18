//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/layout/grid.md
//! @prompt-hash d6ce542e
//! @layer L1
//! @updated 2026-09-30
//!
//! Comportamento de `stdlib/layout::grid`.

use super::*;

pub(crate) fn parse_track_sizing(val: &Value) -> Option<TrackSizing> {
    match val {
        Value::Float(f) => Some(TrackSizing::Fixed(*f)),
        Value::Length(l) => {
            Some(relative_track(crate::entities::rel::Rel { rel: 0.0, abs: *l }))
        }
        Value::Ratio(r) => Some(relative_track(crate::entities::rel::Rel {
            rel: r.0,
            abs: Length::ZERO,
        })),
        Value::Relative(r) => Some(relative_track(*r)),
        Value::Fraction(fr) => Some(TrackSizing::Fraction(*fr)),
        Value::Auto => Some(TrackSizing::Auto),
        Value::Str(s) if s.as_str() == "auto" => Some(TrackSizing::Auto),
        Value::None
        | Value::Bool(_)
        | Value::Int(_)
        | Value::Str(_)
        | Value::Array(_)
        | Value::Dict(_)
        | Value::Module(_)
        | Value::Datetime(_)
        | Value::Func(_)
        | Value::Content(_)
        | Value::LocatedContent(_, _)
        | Value::Angle(_)
        | Value::Color(_)
        | Value::Stroke(_)
        | Value::Align(_)
        | Value::Location(_)
        | Value::Gradient(_)
        | Value::Regex(_)
        | Value::Tiling(_)
        | Value::Bytes(_)
        | Value::Decimal(_)
        | Value::Duration(_)
        | Value::Version(_)
        | Value::Selector(_)
        | Value::Symbol(_)
        | Value::Args(_)
        | Value::State(_)
        | Value::Counter(_)
        | Value::Label(_)
        | Value::Dir(_)
        | Value::Path(_)
        | Value::Type(_)
        | Value::SpotColorant(_) => None,
    }
}

fn relative_track(rel: crate::entities::rel::Rel<Length>) -> TrackSizing {
    if rel.rel == 0.0 && rel.abs.em == 0.0 {
        TrackSizing::Fixed(rel.abs.abs.to_pt())
    } else {
        TrackSizing::Relative(rel)
    }
}

/// Shared Grid/Table conversion. Malformed supplied tracks are errors;
/// dimensional omissions remain the separately inventoried RM1 carrier debt.
pub(crate) fn extract_tracks(
    val: Option<&Value>,
    span: Span,
) -> SourceResult<Vec<TrackSizing>> {
    match val {
        Some(Value::Array(values)) => {
            let mut tracks = Vec::with_capacity(values.len());
            for value in values {
                if let Some(track) = parse_track_sizing(value) {
                    tracks.push(track);
                } else {
                    match value {
                        Value::None
                        | Value::Bool(_)
                        | Value::Int(_)
                        | Value::Float(_)
                        | Value::Str(_)
                        | Value::Array(_)
                        | Value::Dict(_)
                        | Value::Module(_)
                        | Value::Datetime(_)
                        | Value::Func(_)
                        | Value::Content(_)
                        | Value::LocatedContent(_, _)
                        | Value::Auto
                        | Value::Length(_)
                        | Value::Ratio(_)
                        | Value::Relative(_)
                        | Value::Angle(_)
                        | Value::Color(_)
                        | Value::Stroke(_)
                        | Value::Fraction(_)
                        | Value::Align(_)
                        | Value::Location(_)
                        | Value::Gradient(_)
                        | Value::Regex(_)
                        | Value::Tiling(_)
                        | Value::Bytes(_)
                        | Value::Decimal(_)
                        | Value::Duration(_)
                        | Value::Version(_)
                        | Value::Selector(_)
                        | Value::Symbol(_)
                        | Value::Args(_)
                        | Value::State(_)
                        | Value::Counter(_)
                        | Value::Label(_)
                        | Value::Dir(_)
                        | Value::Path(_)
                        | Value::Type(_)
                        | Value::SpotColorant(_) => {
                            return Err(found_diags(
                                span,
                                &["auto", "relative length", "fraction"],
                                value,
                            ));
                        }
                    }
                }
            }
            Ok(tracks)
        }
        Some(Value::Int(count)) => {
            if *count <= 0 {
                return Err(key_diags(span, MessageKey::NumberMustBePositive, vec![]));
            }
            Ok(vec![TrackSizing::Auto; *count as usize])
        }
        Option::None => Ok(vec![]),
        Some(value) => {
            parse_track_sizing(value).map(|track| vec![track]).ok_or_else(|| {
                found_diags(
                    span,
                    &["auto", "relative length", "fraction", "integer", "array"],
                    value,
                )
            })
        }
    }
}

/// Named arguments shared by `grid` and `table`.
pub(crate) const GRID_PROPERTIES: [&str; 9] = [
    "columns",
    "rows",
    "gutter",
    "column-gutter",
    "row-gutter",
    "fill",
    "align",
    "stroke",
    "inset",
];

/// Gutter tracks from `gutter`, `column-gutter` or `row-gutter`.
pub(crate) fn extract_gutters(
    value: &Value,
    span: Span,
) -> SourceResult<Vec<crate::entities::rel::Rel<Length>>> {
    use crate::entities::rel::Rel;
    let zero = || Rel { rel: 0.0, abs: Length::ZERO };
    let one = |value: &Value| {
        if let Value::Length(length) = value {
            Some(Rel { rel: 0.0, abs: *length })
        } else if let Value::Ratio(ratio) = value {
            Some(Rel { rel: ratio.0, abs: Length::ZERO })
        } else if let Value::Relative(rel) = value {
            Some(*rel)
        } else if matches!(value, Value::Auto | Value::Fraction(_)) {
            // Auto and fractional gutters take no fixed space.
            Some(zero())
        } else {
            None
        }
    };
    let error = |value: &Value| {
        found_diags(
            span,
            &["auto", "relative length", "fraction", "integer", "array"],
            value,
        )
    };
    match value {
        Value::Array(items) => items
            .iter()
            .map(|item| one(item).ok_or_else(|| error(item)))
            .collect(),
        Value::Int(count) if *count >= 0 => Ok(vec![zero(); *count as usize]),
        other => one(other).map(|gutter| vec![gutter]).ok_or_else(|| error(other)),
    }
}

/// The span of the value of a named argument, or of the whole call.
pub(crate) fn named_value_span(args: &Args, name: &str) -> Span {
    args.occurrences
        .as_ref()
        .and_then(|occurrences| {
            occurrences.iter().rev().find(|arg| arg.name.as_deref() == Some(name))
        })
        .map_or(args.span, |arg| arg.value_span.or(arg.span).or(args.span))
}

/// The span of the n-th positional argument, or of the whole call.
pub(crate) fn positional_value_span(args: &Args, index: usize) -> Span {
    args.occurrences
        .as_ref()
        .and_then(|items| items.iter().filter(|arg| arg.name.is_none()).nth(index))
        .map_or(args.span, |arg| arg.value_span.or(arg.span).or(args.span))
}

/// A positional child as content: text and `none` are content too.
pub(crate) fn grid_child(args: &Args, index: usize) -> SourceResult<Content> {
    match &args.items[index] {
        Value::Content(content) => Ok(content.clone()),
        Value::Str(text) => Ok(Content::text(text.as_str())),
        Value::None => Ok(Content::Empty),
        Value::Symbol(symbol) => Ok(Content::Symbol(symbol.value.clone())),
        other => {
            Err(found_diags(positional_value_span(args, index), &["content"], other))
        }
    }
}

/// The declared surface of a `grid` or `table` call.
pub(crate) fn grid_spec(
    args: &Args,
) -> SourceResult<crate::entities::elements::grid::GridSpec> {
    let mut spec = crate::entities::elements::grid::GridSpec::default();
    let gutter = |name: &str| {
        args.named
            .get(name)
            .map(|value| extract_gutters(value, named_value_span(args, name)))
            .transpose()
    };
    let both = gutter("gutter")?.unwrap_or_default();
    spec.column_gutter = gutter("column-gutter")?.unwrap_or_else(|| both.clone());
    spec.row_gutter = gutter("row-gutter")?.unwrap_or(both);
    let order: Vec<_> = args
        .occurrences
        .as_ref()
        .map(|items| items.iter().filter_map(|arg| arg.name.clone()).collect())
        .unwrap_or_default();
    let mut names: Vec<_> = order
        .into_iter()
        .filter(|name| args.named.contains_key(name.as_str()))
        .collect();
    for name in args.named.keys() {
        if !names.iter().any(|known| known == name) {
            names.push(name.clone());
        }
    }
    names.dedup();
    spec.named = names
        .into_iter()
        .filter_map(|name| {
            args.named.get(name.as_str()).map(|value| (name, value.clone()))
        })
        .collect();
    Ok(spec)
}

/// Whether a value applies per cell (array or function) rather than to all.
pub(crate) fn celled(value: Option<&Value>) -> bool {
    matches!(value, Some(Value::Array(_) | Value::Func(_)))
}

/// Fields of `grid` and `table`, in the language's declaration order.
const GRID_FIELDS: [&str; 9] = [
    "columns",
    "rows",
    "column-gutter",
    "row-gutter",
    "inset",
    "align",
    "fill",
    "stroke",
    "children",
];

fn track_value(track: &TrackSizing) -> Value {
    match track {
        TrackSizing::Auto => Value::Auto,
        TrackSizing::Fixed(pt) => {
            Value::Relative(crate::entities::rel::Rel { rel: 0.0, abs: Length::pt(*pt) })
        }
        TrackSizing::Fraction(fr) => Value::Fraction(*fr),
        TrackSizing::Relative(rel) => Value::Relative(*rel),
    }
}

/// Sides written with `x`, `y` and `rest` expanded, in left-top-right-bottom order.
fn sides_value(value: &Value, map: impl Fn(&Value) -> Value) -> Value {
    let Value::Dict(dict) = value else { return map(value) };
    let mut out = indexmap::IndexMap::default();
    for (side, axis) in [("left", "x"), ("top", "y"), ("right", "x"), ("bottom", "y")] {
        if let Some(found) =
            dict.get(side).or_else(|| dict.get(axis)).or_else(|| dict.get("rest"))
        {
            out.insert(EcoString::from(side), map(found));
        }
    }
    Value::Dict(out)
}

fn relative(value: &Value) -> Value {
    match value {
        Value::Length(length) => {
            Value::Relative(crate::entities::rel::Rel { rel: 0.0, abs: *length })
        }
        other => other.clone(),
    }
}

/// A child as the cell the language shows it as.
fn as_grid_cell(content: &Content) -> Content {
    match content.source_body() {
        Content::GridCell(_) => content.clone(),
        _ => Content::GridCell(std::sync::Arc::new(
            crate::entities::elements::grid_cell::GridCellElem {
                body: content.clone(),
                x: None,
                y: None,
                colspan: None,
                rowspan: None,
                stroke: None,
                side_strokes: None,
                fill: None,
                align: None,
                inset: None,
                breakable: None,
            },
        )),
    }
}

fn as_table_cell(content: &Content) -> Content {
    match content.source_body() {
        Content::TableCell(_) => content.clone(),
        _ => Content::table_cell(content.clone(), None, None, None, None),
    }
}

/// Children of a `grid` or `table`, in source order where it is known.
fn grid_children(content: &Content) -> Vec<Value> {
    use crate::entities::elements::grid::GridChildOrder;
    let mut out = Vec::new();
    if let Content::Grid(e) = content {
        match &e.source_order {
            Some(order) => {
                for item in order {
                    out.push(match item {
                        GridChildOrder::Cell(i) => as_grid_cell(&e.cells[*i]),
                        GridChildOrder::Header => {
                            e.header.clone().unwrap_or(Content::Empty)
                        }
                        GridChildOrder::Footer => {
                            e.footer.clone().unwrap_or(Content::Empty)
                        }
                        GridChildOrder::HLine(i) => {
                            Content::GridHLine(std::sync::Arc::new(e.hlines[*i].clone()))
                        }
                        GridChildOrder::VLine(i) => {
                            Content::GridVLine(std::sync::Arc::new(e.vlines[*i].clone()))
                        }
                    });
                }
            }
            None => out.extend(e.cells.iter().map(as_grid_cell)),
        }
    } else if let Content::Table(e) = content {
        match &e.items {
            Some(items) => {
                out.extend(items.iter().map(|item| match item.source_body() {
                    Content::TableHeader(_) | Content::TableFooter(_) => item.clone(),
                    _ => as_table_cell(item),
                }))
            }
            None => {
                out.extend(e.header.clone());
                out.extend(e.children.iter().map(as_table_cell));
                out.extend(e.footer.clone());
            }
        }
    }
    out.into_iter().map(Value::Content).collect()
}

/// A field of a `grid` or `table` as the language reads it.
pub(crate) fn grid_field(content: &Content, field: &str) -> Option<Option<Value>> {
    let (spec, columns, rows) = if let Content::Grid(e) = content {
        (e.spec.as_deref(), &e.columns, &e.rows)
    } else if let Content::Table(e) = content {
        (e.spec.as_deref(), &e.columns, &e.rows)
    } else {
        return None;
    };
    if !GRID_FIELDS.contains(&field) {
        return None;
    }
    let named = |name: &str| spec.and_then(|spec| spec.named(name));
    let gutter = |name: &str, gutters: &[crate::entities::rel::Rel<Length>]| {
        (named(name).is_some() || named("gutter").is_some())
            .then(|| Value::Array(gutters.iter().map(|g| Value::Relative(*g)).collect()))
    };
    Some(match field {
        "children" => Some(Value::Array(grid_children(content))),
        "columns" => named("columns")
            .map(|_| Value::Array(columns.iter().map(track_value).collect())),
        "rows" => {
            named("rows").map(|_| Value::Array(rows.iter().map(track_value).collect()))
        }
        "column-gutter" => {
            spec.and_then(|spec| gutter("column-gutter", &spec.column_gutter))
        }
        "row-gutter" => spec.and_then(|spec| gutter("row-gutter", &spec.row_gutter)),
        "inset" => named("inset").map(|value| sides_value(value, relative)),
        "stroke" => named("stroke").map(|value| sides_value(value, Value::clone)),
        other => named(other).cloned(),
    })
}

pub(crate) fn prepared_table_fields(
    content: &Content,
    chain: &crate::entities::style_chain::StyleChain,
) -> Option<Vec<(&'static str, Value)>> {
    if !matches!(content, Content::Table(_)) {
        return None;
    }
    let span = content.source_span();
    let declared = |name: &str| chain.custom(&format!("table.{name}"));
    let tracks = |name: &str| {
        declared(name)
            .and_then(|value| extract_tracks(Some(value), span).ok())
            .map(|tracks| Value::Array(tracks.iter().map(track_value).collect()))
            .unwrap_or(Value::Array(vec![]))
    };
    let gutters = |name: &str| {
        declared(name)
            .or_else(|| declared("gutter"))
            .and_then(|value| extract_gutters(value, span).ok())
            .map(|gutters| {
                Value::Array(gutters.into_iter().map(Value::Relative).collect())
            })
            .unwrap_or(Value::Array(vec![]))
    };
    Some(
        GRID_FIELDS
            .iter()
            .map(|name| {
                let value =
                    grid_field(content, name).flatten().unwrap_or_else(|| match *name {
                        "columns" | "rows" => tracks(name),
                        "column-gutter" | "row-gutter" => gutters(name),
                        "inset" => declared(name)
                            .map(|value| sides_value(value, relative))
                            .unwrap_or(Value::Relative(crate::entities::rel::Rel {
                                rel: 0.0,
                                abs: Length::pt(5.0),
                            })),
                        "align" => declared(name).cloned().unwrap_or(Value::Auto),
                        "stroke" => declared(name)
                            .map(|value| sides_value(value, Value::clone))
                            .unwrap_or_else(|| {
                                Value::Stroke(std::sync::Arc::new(
                                    crate::entities::geometry::Stroke::default(),
                                ))
                            }),
                        other => declared(other).cloned().unwrap_or(Value::None),
                    });
                (*name, value)
            })
            .collect(),
    )
}

/// The fields of a `grid` or `table` that are set, in declaration order.
pub(crate) fn grid_fields(content: &Content) -> Option<Vec<(&'static str, Value)>> {
    if !matches!(content, Content::Grid(_) | Content::Table(_)) {
        return None;
    }
    Some(
        GRID_FIELDS
            .iter()
            .filter_map(|name| {
                grid_field(content, name).flatten().map(|value| (*name, value))
            })
            .collect(),
    )
}

/// A table child given to a grid, with the hint naming its grid counterpart.
fn table_child_in_grid(
    args: &Args,
    index: usize,
    key: MessageKey,
    item: &str,
) -> Vec<SourceDiagnostic> {
    let hint = crate::entities::source_result::Message::new(
        MessageKey::UseCommandInstead,
        vec![MessageArg::Text(item.into())],
    );
    key_diags(positional_value_span(args, index), key, vec![])
        .into_iter()
        .map(|diagnostic| diagnostic.with_hint(hint.clone()))
        .collect()
}

fn structural_child(child: Content) -> Content {
    let mut wrappers: Vec<&Content> = Vec::new();
    let mut inner = &child;
    loop {
        if let Content::Source(source) = inner {
            wrappers.push(inner);
            inner = &source.body;
        } else if let Content::ShowRecipe(recipe) = inner {
            wrappers.push(inner);
            inner = &recipe.body;
        } else {
            break;
        }
    }
    if !wrappers
        .iter()
        .any(|wrapper| matches!(wrapper, Content::ShowRecipe(_)))
    {
        return child;
    }
    let wrapped = |body: &Content| {
        wrappers.iter().rev().fold(body.clone(), |body, wrapper| {
            if let Content::Source(source) = wrapper {
                Content::Source(std::sync::Arc::new(
                    crate::entities::content::SourceContent { body, span: source.span },
                ))
            } else if let Content::ShowRecipe(recipe) = wrapper {
                let mut recipe = recipe.as_ref().clone();
                recipe.body = body;
                Content::ShowRecipe(std::sync::Arc::new(recipe))
            } else {
                body
            }
        })
    };
    if matches!(
        inner,
        Content::GridHLine(_)
            | Content::GridVLine(_)
            | Content::TableHLine(_)
            | Content::TableVLine(_)
            | Content::TableHeader(_)
            | Content::TableFooter(_)
    ) {
        return inner.clone();
    }
    if let Content::GridHeader(header) = inner {
        let mut header = header.as_ref().clone();
        header.body = wrap_parts(&header.body, wrapped);
        return Content::GridHeader(std::sync::Arc::new(header));
    }
    if let Content::GridFooter(footer) = inner {
        let mut footer = footer.as_ref().clone();
        footer.body = wrap_parts(&footer.body, wrapped);
        return Content::GridFooter(std::sync::Arc::new(footer));
    }
    child
}

fn wrap_parts(body: &Content, wrapped: impl Fn(&Content) -> Content) -> Content {
    if let Content::Sequence(parts) = body.source_body() {
        return Content::Sequence(
            parts
                .iter()
                .map(|part| {
                    if matches!(
                        part.source_body(),
                        Content::GridHLine(_) | Content::GridVLine(_)
                    ) {
                        part.clone()
                    } else {
                        wrapped(part)
                    }
                })
                .collect::<Vec<_>>()
                .into(),
        );
    }
    if matches!(body.source_body(), Content::Empty) {
        return body.clone();
    }
    wrapped(body)
}

fn collapsed_sides(sides: Sides<Option<Value>>) -> Value {
    if sides.left == sides.top && sides.left == sides.right && sides.left == sides.bottom
    {
        if let Some(value) = &sides.left {
            return value.clone();
        }
    }
    let mut dict = indexmap::IndexMap::default();
    for (key, side) in [
        ("left", sides.left),
        ("top", sides.top),
        ("right", sides.right),
        ("bottom", sides.bottom),
    ] {
        if let Some(value) = side {
            dict.insert(EcoString::from(key), value);
        }
    }
    Value::Dict(dict)
}

fn resolved_cell_strokes(
    e: &crate::entities::elements::grid_cell::GridCellElem,
) -> Sides<Option<Value>> {
    use crate::entities::elements::table_cell::TableCellProperties;
    let own = e
        .side_strokes
        .as_ref()
        .and_then(|strokes| strokes.own.clone())
        .or_else(|| e.stroke.clone().map(|stroke| Sides::uniform(Some(Some(stroke)))));
    let grid = e.side_strokes.as_ref().and_then(|strokes| strokes.grid.clone());
    let side =
        |own: Option<&Option<Option<crate::entities::geometry::Stroke>>>,
         grid: Option<&Option<Option<crate::entities::geometry::Stroke>>>| {
            let grid = grid.cloned().flatten().flatten();
            let stroke = match own {
                Some(Some(Some(stroke))) => {
                    Some(TableCellProperties::fold_stroke(stroke, grid.as_ref()))
                }
                Some(Some(None)) => None,
                Some(None) | None => grid,
            };
            Some(
                stroke.map_or(Value::None, |stroke| {
                    Value::Stroke(std::sync::Arc::new(stroke))
                }),
            )
        };
    Sides::new(
        side(own.as_ref().map(|s| &s.left), grid.as_ref().map(|s| &s.left)),
        side(own.as_ref().map(|s| &s.top), grid.as_ref().map(|s| &s.top)),
        side(own.as_ref().map(|s| &s.right), grid.as_ref().map(|s| &s.right)),
        side(own.as_ref().map(|s| &s.bottom), grid.as_ref().map(|s| &s.bottom)),
    )
}

/// The set fields of a grid cell, in declaration order.
pub(crate) fn grid_cell_fields(content: &Content) -> Option<Vec<(&'static str, Value)>> {
    let Content::GridCell(e) = content else { return None };
    let int = |value: Option<usize>| value.map(|v| Value::Int(v as i64));
    let offset = |length: Length| {
        Value::Relative(crate::entities::rel::Rel { rel: 0.0, abs: length })
    };
    if crate::compiler::realize::grid::is_resolved(e) {
        let inset = e.inset.unwrap_or_else(|| Sides::uniform(Length::ZERO));
        return Some(vec![
            ("body", Value::Content(e.body.clone())),
            ("x", int(e.x).unwrap_or(Value::Int(0))),
            ("y", int(e.y).unwrap_or(Value::Int(0))),
            ("colspan", int(e.colspan).unwrap_or(Value::Int(1))),
            ("rowspan", int(e.rowspan).unwrap_or(Value::Int(1))),
            (
                "inset",
                collapsed_sides(Sides::new(
                    Some(offset(inset.left)),
                    Some(offset(inset.top)),
                    Some(offset(inset.right)),
                    Some(offset(inset.bottom)),
                )),
            ),
            ("align", e.align.map_or(Value::Auto, Value::Align)),
            ("fill", e.fill.clone().map_or(Value::None, Value::Color)),
            ("stroke", collapsed_sides(resolved_cell_strokes(e))),
            ("breakable", Value::Bool(e.breakable.unwrap_or(true))),
        ]);
    }
    let fields: [(&'static str, Option<Value>); 10] = [
        ("body", Some(Value::Content(e.body.clone()))),
        ("x", int(e.x)),
        ("y", int(e.y)),
        ("colspan", int(e.colspan)),
        ("rowspan", int(e.rowspan)),
        ("inset", e.inset.map(|sides| offset(sides.left))),
        ("align", e.align.map(Value::Align)),
        ("fill", e.fill.clone().map(Value::Color)),
        ("stroke", e.stroke.clone().map(|s| Value::Stroke(std::sync::Arc::new(s)))),
        ("breakable", e.breakable.map(Value::Bool)),
    ];
    Some(
        fields
            .into_iter()
            .filter_map(|(name, value)| value.map(|v| (name, v)))
            .collect(),
    )
}

/// `grid(columns?, rows?, ...cells)` → `Content::Grid`.
pub fn native_grid(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    for key in args.named.keys() {
        if !GRID_PROPERTIES.contains(&key.as_str()) {
            return Err(unexpected_named_diags(named_value_span(args, key), key));
        }
    }
    let mut columns =
        extract_tracks(args.named.get("columns"), named_value_span(args, "columns"))?;
    let mut rows =
        extract_tracks(args.named.get("rows"), named_value_span(args, "rows"))?;
    if columns.is_empty() {
        columns = vec![TrackSizing::Auto];
    }
    if rows.is_empty() {
        rows = vec![TrackSizing::Auto];
    }
    let spec = grid_spec(args)?;

    // Uniform values apply here; arrays and functions apply per cell when
    // the grid is realized.
    let align = match args.named.get("align") {
        Some(Value::Align(a)) => Some(*a),
        Some(Value::Auto | Value::None) | None => None,
        Some(value) if celled(Some(value)) => None,
        Some(other) => {
            return Err(found_diags(
                named_value_span(args, "align"),
                &["alignment", "array", "function", "auto"],
                other,
            ))
        }
    };
    let inset = match args.named.get("inset") {
        None | Some(Value::None | Value::Auto) => Sides::uniform(Length::pt(0.0)),
        Some(value) if celled(Some(value)) => Sides::uniform(Length::pt(0.0)),
        Some(value) => {
            let sides =
                crate::entities::elements::table_cell::TableCellProperties::style_inset(
                    value,
                )
                .ok_or_else(|| {
                    found_diags(
                        named_value_span(args, "inset"),
                        &["relative length", "dictionary", "array", "function", "none"],
                        value,
                    )
                })?;
            Sides::new(
                sides.left.unwrap_or(Length::ZERO),
                sides.top.unwrap_or(Length::ZERO),
                sides.right.unwrap_or(Length::ZERO),
                sides.bottom.unwrap_or(Length::ZERO),
            )
        }
    };

    let mut header: Option<Content> = None;
    let mut footer: Option<Content> = None;
    let mut source_order = Vec::new();
    // Children in document order; headers and footer keep their position.
    let mut ordered: Vec<Content> = Vec::new();
    let mut cells: Vec<Content> = Vec::new();
    let mut hlines: Vec<crate::entities::elements::grid_hline::GridHLineElem> =
        Vec::new();
    let mut vlines: Vec<crate::entities::elements::grid_vline::GridVLineElem> =
        Vec::new();
    // P512 — linhas guardam a linha/coluna corrente da colocação automática.
    let num_cols = columns.len().max(1);
    let mut row = 0usize;
    let mut col = 0usize;
    for index in 0..args.items.len() {
        let c = structural_child(grid_child(args, index)?);
        use crate::entities::elements::grid::GridChildOrder;
        match c.source_body() {
            Content::GridHLine(e) => {
                let mut h = (**e).clone();
                if h.row == usize::MAX {
                    if h.position == "auto" {
                        h.position = if col == 0 {
                            EcoString::from("top")
                        } else {
                            EcoString::from("bottom")
                        };
                    }
                    h.row = row;
                } else if h.position == "auto" {
                    h.position = EcoString::from("top");
                }
                source_order.push(GridChildOrder::HLine(hlines.len()));
                ordered.push(c.clone());
                hlines.push(h);
            }
            Content::GridVLine(e) => {
                let mut vline = (**e).clone();
                if vline.position == "auto" {
                    vline.position = EcoString::from("start");
                }
                if vline.col == usize::MAX {
                    // Grid lines package — after the latest automatically
                    // placed cell, like the language: a completed row puts
                    // the line at the end border, not back at the start.
                    vline.col = if col == 0 && row > 0 { num_cols } else { col };
                }
                source_order.push(GridChildOrder::VLine(vlines.len()));
                ordered.push(c.clone());
                vlines.push(vline);
            }
            // Grid lines package — table lines are not grid lines.
            Content::TableHLine(_) => {
                return Err(table_child_in_grid(
                    args,
                    index,
                    MessageKey::TableHlineAsGridLine,
                    "grid.hline",
                ));
            }
            Content::TableVLine(_) => {
                return Err(table_child_in_grid(
                    args,
                    index,
                    MessageKey::TableVlineAsGridLine,
                    "grid.vline",
                ));
            }
            // P772i — header and footer are children, outside auto-placement.
            // ref: lab/typst-original/crates/typst-library/src/layout/grid/mod.rs:486-500
            Content::TableHeader(_) => {
                return Err(table_child_in_grid(
                    args,
                    index,
                    MessageKey::TableHeaderAsGridHeader,
                    "grid.header",
                ));
            }
            Content::TableFooter(_) => {
                return Err(table_child_in_grid(
                    args,
                    index,
                    MessageKey::TableFooterAsGridFooter,
                    "grid.footer",
                ));
            }
            Content::GridHeader(_) => {
                ordered.push(c.clone());
                if header.is_none() {
                    source_order.push(GridChildOrder::Header);
                    header = Some(c.clone());
                }
            }
            Content::GridFooter(_) => {
                if footer.is_some() {
                    return Err(key_diags(
                        positional_value_span(args, index),
                        MessageKey::MoreThanOneFooter,
                        vec![],
                    ));
                }
                source_order.push(GridChildOrder::Footer);
                ordered.push(c.clone());
                footer = Some(c.clone());
            }
            Content::TableCell(_) => {
                return Err(table_child_in_grid(
                    args,
                    index,
                    MessageKey::TableCellAsGridCell,
                    "grid.cell",
                ));
            }
            _ => {
                source_order.push(GridChildOrder::Cell(cells.len()));
                ordered.push(c.clone());
                cells.push(c.clone());
                col += 1;
                if col >= num_cols {
                    col = 0;
                    row += 1;
                }
            }
        }
    }
    // P726 — `stroke: none` draws nothing.
    let stroke = match args.named.get("stroke") {
        Some(Value::None) | None => None,
        // Arrays, functions and sides apply per cell when the grid is realized.
        Some(Value::Array(_) | Value::Func(_) | Value::Dict(_)) => None,
        Some(val) => Some(extract_stroke(val, "grid", "stroke")?),
    };
    let fill = match args.named.get("fill") {
        Some(Value::Color(c)) => Some(c.clone()),
        Some(Value::None) | None => None,
        Some(value) if celled(Some(value)) => None,
        Some(other) => {
            return Err(found_diags(
                named_value_span(args, "fill"),
                &["color", "gradient", "tiling", "none", "array", "function"],
                other,
            ))
        }
    };

    // Without explicit lines, a grid with row groups keeps its children in
    // document order: the layout places them and derives the groups.
    if header.is_some() || footer.is_some() {
        source_order = (0..ordered.len())
            .map(crate::entities::elements::grid::GridChildOrder::Cell)
            .collect();
        cells = ordered;
        header = None;
        footer = None;
        hlines.clear();
        vlines.clear();
    }
    Ok(Value::Content(Content::Grid(std::sync::Arc::new(
        crate::entities::elements::grid::GridElem {
            source_order: Some(source_order),
            columns,
            rows,
            cells,
            hlines,
            vlines,
            gutter: None,
            align,
            inset,
            header,
            footer,
            stroke,
            fill,
            spec: Some(std::sync::Arc::new(spec)),
        },
    ))))
}

#[cfg(test)]
mod batch_f_tests {
    use super::*;

    use crate::contracts::world::World;
    use crate::entities::{
        font_book::FontBook,
        source::Source,
        world_types::{Bytes, Datetime, FileError, FileResult, Font, Library},
    };
    #[derive(Default)]
    struct TestWorld {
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
            FileId::from_raw(std::num::NonZeroU16::new(1).unwrap())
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
    fn call(args: &Args) -> SourceResult<Value> {
        let world = TestWorld::default();
        native_grid(&mut EvalContext::new(), args, &world, world.main())
    }

    fn at(start: usize) -> Span {
        Span::from_range(
            FileId::from_raw(std::num::NonZeroU16::new(1).unwrap()),
            start..start + 1,
        )
    }
    fn named(name: &str, value: Value) -> Args {
        use crate::entities::args::ArgOccurrence;
        Args::from_occurrences(
            at(1),
            vec![
                ArgOccurrence {
                    name: None,
                    value: Value::Content(Content::text("X")),
                    span: at(2),
                    value_span: at(3),
                },
                ArgOccurrence {
                    name: Some(name.into()),
                    value,
                    span: at(4),
                    value_span: at(5),
                },
            ],
        )
    }

    #[test]
    fn batch_f_grid_rejects_invalid_array_member_at_array_value_span() {
        let args = named(
            "columns",
            Value::Array(vec![
                Value::Length(Length::pt(2.0)),
                Value::Bool(true),
                Value::Length(Length::pt(3.0)),
            ]),
        );
        let errors = call(&args).unwrap_err();
        assert_eq!(
            crate::entities::source_result::described(&errors[0]),
            "ExpectedFound(auto|relative length|fraction, boolean)"
        );
        assert_eq!(errors[0].span, at(5));
    }
    #[test]
    fn batch_f_grid_rejects_malformed_scalar_and_nonpositive_counts() {
        for (value, message) in [
            (
                Value::None,
                "ExpectedFound(auto|relative length|fraction|integer|array, none)",
            ),
            (
                Value::Str("bad".into()),
                "ExpectedFound(auto|relative length|fraction|integer|array, string)",
            ),
            (Value::Int(0), "NumberMustBePositive"),
            (Value::Int(-1), "NumberMustBePositive"),
        ] {
            let errors = call(&named("rows", value)).unwrap_err();
            assert_eq!(crate::entities::source_result::described(&errors[0]), message);
            assert_eq!(errors[0].span, at(5));
        }
    }
    #[test]
    fn batch_f_grid_columns_error_precedes_rows_and_gutter() {
        let mut args = named("columns", Value::Bool(true));
        args.named.insert("rows".into(), Value::None);
        args.named.insert("gutter".into(), Value::None);
        let errors = call(&args).unwrap_err();
        assert_eq!(
            crate::entities::source_result::described(&errors[0]),
            "ExpectedFound(auto|relative length|fraction|integer|array, boolean)"
        );
        assert_eq!(errors[0].span, at(5));
    }
    #[test]
    fn batch_f_grid_preserves_valid_order_and_legacy_tracks() {
        let args = named(
            "columns",
            Value::Array(vec![
                Value::Length(Length::pt(-2.0)),
                Value::Auto,
                Value::Fraction(3.0),
                Value::Float(4.0),
                Value::Str("auto".into()),
            ]),
        );
        let Value::Content(Content::Grid(grid)) = call(&args).unwrap() else {
            panic!("grid")
        };
        assert_eq!(
            grid.columns,
            vec![
                TrackSizing::Fixed(-2.0),
                TrackSizing::Auto,
                TrackSizing::Fraction(3.0),
                TrackSizing::Fixed(4.0),
                TrackSizing::Auto
            ]
        );
        for value in [Value::Array(vec![]), Value::Int(1)] {
            let Value::Content(Content::Grid(grid)) =
                call(&named("columns", value)).unwrap()
            else {
                panic!("grid")
            };
            assert_eq!(grid.columns, vec![TrackSizing::Auto]);
        }
    }
    #[test]
    fn relative_tracks_keep_their_position_and_relative_length() {
        use crate::entities::rel::Rel;
        let em = |em: f64| Length { abs: Abs::ZERO, em };
        let args = named(
            "columns",
            Value::Array(vec![
                Value::Length(em(3.0)),
                Value::Ratio(crate::entities::layout_types::Ratio(0.5)),
                Value::Relative(Rel { rel: 0.05, abs: em(1.0) }),
                Value::Relative(Rel { rel: 0.0, abs: Length::pt(2.0) }),
            ]),
        );
        let Value::Content(Content::Grid(grid)) = call(&args).unwrap() else {
            panic!("grid")
        };
        assert_eq!(
            grid.columns,
            vec![
                TrackSizing::Relative(Rel { rel: 0.0, abs: em(3.0) }),
                TrackSizing::Relative(Rel { rel: 0.5, abs: Length::ZERO }),
                TrackSizing::Relative(Rel { rel: 0.05, abs: em(1.0) }),
                TrackSizing::Fixed(2.0),
            ]
        );
        assert_eq!(
            track_value(&grid.columns[2]),
            Value::Relative(Rel { rel: 0.05, abs: em(1.0) })
        );
        let scalar =
            named("rows", Value::Ratio(crate::entities::layout_types::Ratio(0.25)));
        let Value::Content(Content::Grid(grid)) = call(&scalar).unwrap() else {
            panic!("grid")
        };
        assert_eq!(
            grid.rows,
            vec![TrackSizing::Relative(Rel { rel: 0.25, abs: Length::ZERO })]
        );
    }
}

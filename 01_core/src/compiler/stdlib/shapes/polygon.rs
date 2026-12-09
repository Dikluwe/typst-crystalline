//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/shapes/polygon.md
//! @prompt-hash 102ddeda
//! @layer L1
//! @updated 2026-09-30

use super::*;

/// `polygon(pt1, pt2, ...; fill?, stroke?)` → `Content::Shape { kind: Path, ... }`.
///
/// Cada argumento posicional é um array `[x, y]` de `Rel<Length>`; ver
/// `extract_vertex`.
/// Bbox calculada via `geometry::path_bbox` (analítica para CubicTo;
/// equivalente a min/max para LineTo-only — P277 consolidação DEBT-33).
pub fn native_polygon(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    let vertices = args
        .items
        .iter()
        .enumerate()
        .map(|(i, val)| extract_vertex(val, i))
        .collect::<SourceResult<Vec<_>>>()?;
    let relative = vertices
        .iter()
        .flatten()
        .any(|axis| axis.rel != 0.0 || axis.abs.em != 0.0);

    let (fill, fill_rule, stroke) =
        super::paint::path_paint(&args.named, "polygon", &|_| args.span)?;

    if relative {
        let unbounded = |value: f64| value.is_nan() || value == f64::INFINITY;
        if vertices
            .iter()
            .flatten()
            .any(|axis| unbounded(axis.abs.abs.to_pt()) || unbounded(axis.abs.em))
        {
            return Err(key_diags(args.span, MessageKey::PolygonInfiniteSize, vec![]));
        }
        return Ok(Value::Content(Content::Shape(Arc::new(ShapeElem {
            origin: crate::entities::elements::shape::ShapeOrigin::Polygon,
            rect_radius: None,
            rect_stroke: None,
            relative_line: None,
            kind: ShapeKind::Path(Vec::new()),
            width: None,
            height: None,
            fill,
            stroke,
            fill_rule,
            extra: crate::entities::elements::shape::ShapeExtra {
                named: Some(Arc::new(args.named.clone())),
                items: Some(Arc::new(args.items.clone())),
                vertices: Some(Arc::new(vertices)),
                ..Default::default()
            },
        }))));
    }

    let mut path_items: Vec<PathItem> = Vec::new();
    for (i, [x, y]) in vertices.iter().enumerate() {
        let point = Point { x: Pt(x.abs.abs.to_pt()), y: Pt(y.abs.abs.to_pt()) };
        if i == 0 {
            path_items.push(PathItem::MoveTo(point));
        } else {
            path_items.push(PathItem::LineTo(point));
        }
    }

    if !path_items.is_empty() {
        path_items.push(PathItem::ClosePath);
    }

    // ref: lab/typst-original/crates/typst-layout/src/shapes.rs:321-323
    // The language measures a polygon from the origin: its size is the
    // largest vertex, never negative, and an infinite size is an error.
    let (_, _, max_x, max_y) = if path_items.is_empty() {
        (0.0, 0.0, 0.0, 0.0)
    } else {
        crate::entities::geometry::path_bbox(&path_items)
    };
    if !max_x.is_finite() || !max_y.is_finite() {
        return Err(key_diags(args.span, MessageKey::PolygonInfiniteSize, vec![]));
    }
    let width = Some(Box::new(Value::Float(max_x.max(0.0))));
    let height = Some(Box::new(Value::Float(max_y.max(0.0))));

    Ok(Value::Content(Content::Shape(Arc::new(ShapeElem {
        origin: crate::entities::elements::shape::ShapeOrigin::Polygon,
        rect_radius: None,
        rect_stroke: None,
        relative_line: None,
        kind: ShapeKind::Path(path_items),
        width,
        height,
        fill,
        stroke,
        fill_rule,
        extra: crate::entities::elements::shape::ShapeExtra {
            named: Some(Arc::new(args.named.clone())),
            items: Some(Arc::new(args.items.clone())),
            ..Default::default()
        },
    }))))
}

// ── P1473 — `polygon.regular(fill?, stroke?, size?, vertices?)` ─────────────

/// `polygon.regular(fill?, stroke?, size?, vertices?)` — constructor
/// qualificado que gera um polígono regular circunscrito num círculo de
/// diâmetro `size` (default `1em`), com `vertices` lados (default `3`, `u64`).
///
/// Algoritmo byte-a-byte da fonte pinada
/// (`lab/typst-original/crates/typst-library/src/visualize/polygon.rs:53-88`):
/// mesma fórmula de ângulo (offset `PI*(1/2 − 1/vertices)` + rotação
/// `(i/vertices)·2π`, equivalente a `Angle::from_ratio` = `ratio·TAU`), mesma
/// normalização de bbox por `horizontal_offset`/`vertical_offset` (fold com
/// acumulador inicial `(radius, radius)`, **não** o primeiro ponto). O loop
/// `0..=vertices` (N+1, inclusive) fecha a forma repetindo o primeiro vértice
/// no fim — mesmo comportamento do vanilla (medido: `vertices: 3` devolve 4
/// pares). Reutiliza `PathItem::MoveTo`/`LineTo`/`ClosePath`, `parse_paint`,
/// `parse_shape_stroke`, `path_bbox` e o fallback determinístico P732 já
/// usados por `native_polygon` (mesmo `Content::Shape(ShapeKind::Path(...))`),
/// sem criar `PolygonRegularElem` nem variante nova de `Content`.
///
/// **Decisão de implementação (P1473, Agente A):** `size` default `1em` não é
/// resolvível em tempo de eval — esta função, como `native_polygon`/
/// `native_curve`, não tem acesso a `engine.styles` (assinatura nativa de 4
/// argumentos, sem `Engine`). Resolve o default contra o font-size root do
/// crate (`entities::style_chain::StyleChain::default_chain()`: `size:
/// Some(11.0)`), mesmo valor usado como default em todo o cristalino quando
/// não há `engine` disponível. `size:` explícito aceita `Length`/`Float`/
/// `Int`; só a componente `.abs` de `Length` é usada (paridade com
/// `vertex_component`/`native_rect` — `em` explícito não resolve em tempo de
/// eval, mesma limitação pré-existente).
pub fn native_polygon_regular(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    // Fonte pinada: `regular` não tem posicionais — qualquer positional é erro.
    if !args.items.is_empty() {
        return Err(unexpected_arg_diags(Span::detached()));
    }
    for key in args.named.keys() {
        if !matches!(key.as_str(), "fill" | "stroke" | "size" | "vertices") {
            return Err(unexpected_named_diags(Span::detached(), key));
        }
    }

    // Default root font-size do crate quando `engine.styles` não está
    // disponível (ver nota de decisão acima) — `entities/style_chain.rs`
    // `StyleChain::default_chain()`.
    const DEFAULT_ROOT_SIZE_PT: f64 = 11.0;

    let size_pt = match args.named.get("size") {
        None => DEFAULT_ROOT_SIZE_PT,
        Some(Value::Length(l)) => l.abs.to_pt(),
        Some(Value::Float(f)) => *f,
        Some(Value::Int(i)) => *i as f64,
        Some(other) => {
            return Err(found_length_diags(Span::detached(), &["length"], other));
        }
    };

    let vertices: u64 = match args.named.get("vertices") {
        None => 3,
        Some(Value::Int(n)) if *n < 0 => {
            return Err(key_diags(
                Span::detached(),
                MessageKey::NumberMustBeAtLeastZero,
                vec![],
            ));
        }
        Some(Value::Int(n)) => *n as u64,
        Some(other) => {
            return Err(found_diags(Span::detached(), &["integer"], other));
        }
    };

    let radius = size_pt / 2.0;
    let angle = |i: f64| -> f64 {
        let offset = std::f64::consts::PI * (0.5 - 1.0 / vertices as f64);
        let rotation = (i / vertices as f64) * std::f64::consts::TAU;
        offset + rotation
    };

    let (horizontal_offset, vertical_offset) = (0..=vertices)
        .map(|v| {
            let a = angle(v as f64);
            ((radius * libm::cos(a)) + radius, (radius * libm::sin(a)) + radius)
        })
        .fold((radius, radius), |(min_x, min_y), (v_x, v_y)| {
            (min_x.min(v_x), min_y.min(v_y))
        });

    let points: Vec<(f64, f64)> = (0..=vertices)
        .map(|v| {
            let a = angle(v as f64);
            let x = (radius * libm::cos(a)) + radius - horizontal_offset;
            let y = (radius * libm::sin(a)) + radius - vertical_offset;
            (x, y)
        })
        .collect();

    let mut path_items: Vec<PathItem> = Vec::with_capacity(points.len() + 1);
    for (i, (x, y)) in points.iter().enumerate() {
        if i == 0 {
            path_items.push(PathItem::MoveTo(Point { x: Pt(*x), y: Pt(*y) }));
        } else {
            path_items.push(PathItem::LineTo(Point { x: Pt(*x), y: Pt(*y) }));
        }
    }
    path_items.push(PathItem::ClosePath);

    let fill = args
        .named
        .get("fill")
        .map(|value| parse_paint(value, args.span))
        .transpose()?
        .flatten();
    let parsed_stroke = args
        .named
        .get("stroke")
        .map(|value| parse_shape_stroke(value, "polygon.regular"))
        .transpose()?;

    // P732 — mesmo fallback determinístico de `native_polygon`: sem fill nem
    // stroke → stroke preta de 1pt; com fill sem stroke → sem stroke.
    let stroke = if fill.is_none() && parsed_stroke.is_none() {
        Some(Stroke {
            paint: Paint::Solid(Color::rgb(0, 0, 0)),
            thickness: crate::entities::layout_types::Length::pt(1.0),
            overhang: false,
            ..Stroke::default()
        })
    } else {
        parsed_stroke
    };

    let (min_x, min_y, max_x, max_y) = crate::entities::geometry::path_bbox(&path_items);
    let width =
        if max_x > min_x { Some(Box::new(Value::Float(max_x - min_x))) } else { None };
    let height =
        if max_y > min_y { Some(Box::new(Value::Float(max_y - min_y))) } else { None };

    Ok(Value::Content(Content::Shape(Arc::new(ShapeElem {
        extra: Default::default(),
        origin: crate::entities::elements::shape::ShapeOrigin::Geometry,
        rect_radius: None,
        rect_stroke: None,
        relative_line: None,
        kind: ShapeKind::Path(path_items),
        width,
        height,
        fill,
        stroke,
        fill_rule: FillRule::NonZero,
    }))))
}

#[cfg(test)]
mod tests {
    use super::super::atomization_test_support::call;
    use super::*;

    #[test]
    fn preserves_shape_behavior() {
        let vertex = |x, y| {
            Value::Array(vec![Value::Length(Length::pt(x)), Value::Length(Length::pt(y))])
        };
        let args = Args::positional(vec![
            vertex(0.0, 0.0),
            vertex(10.0, 0.0),
            vertex(0.0, 10.0),
        ]);
        assert!(matches!(
            call(native_polygon, args).unwrap(),
            Value::Content(Content::Shape(_))
        ));
    }

    fn vertex(x: f64, y: f64) -> Value {
        Value::Array(vec![Value::Length(Length::pt(x)), Value::Length(Length::pt(y))])
    }

    #[test]
    fn polygon_is_measured_from_the_origin() {
        let args = Args::positional(vec![
            vertex(20.0, 20.0),
            vertex(40.0, 40.0),
            vertex(20.0, 40.0),
        ]);
        let Value::Content(Content::Shape(shape)) = call(native_polygon, args).unwrap()
        else {
            panic!("polygon must be a shape");
        };
        assert_eq!(shape.width.as_deref(), Some(&Value::Float(40.0)));
        assert_eq!(shape.height.as_deref(), Some(&Value::Float(40.0)));
    }

    #[test]
    fn relative_vertices_wait_for_the_region() {
        use crate::entities::layout_types::Ratio;
        use crate::entities::rel::Rel;
        let items = vec![
            vertex(0.0, 0.0),
            Value::Array(vec![Value::Ratio(Ratio(1.0)), Value::Length(Length::pt(5.0))]),
            Value::Array(vec![Value::Ratio(Ratio(0.5)), Value::Length(Length::em(1.0))]),
        ];
        let Value::Content(Content::Shape(shape)) =
            call(native_polygon, Args::positional(items.clone())).unwrap()
        else {
            panic!("polygon must be a shape");
        };
        let at = |rel: f64, abs: Length| Rel { rel, abs };
        assert_eq!(
            shape.extra.vertices.as_deref().map(Vec::as_slice),
            Some(
                &[
                    [at(0.0, Length::pt(0.0)), at(0.0, Length::pt(0.0))],
                    [at(1.0, Length::ZERO), at(0.0, Length::pt(5.0))],
                    [at(0.5, Length::ZERO), at(0.0, Length::em(1.0))],
                ][..]
            )
        );
        assert_eq!(shape.kind, ShapeKind::Path(Vec::new()));
        assert_eq!((shape.width.as_deref(), shape.height.as_deref()), (None, None));
        assert_eq!(shape.extra.items.as_deref(), Some(&items));
    }

    #[test]
    fn absolute_vertices_keep_their_eval_geometry() {
        let Value::Content(Content::Shape(shape)) = call(
            native_polygon,
            Args::positional(vec![vertex(0.0, 0.0), vertex(4.0, 2.0)]),
        )
        .unwrap() else {
            panic!("polygon must be a shape");
        };
        assert_eq!(shape.extra.vertices, None);
    }

    #[test]
    fn relative_vertices_still_reject_an_infinite_size() {
        let args = Args::positional(vec![Value::Array(vec![
            Value::Relative(crate::entities::rel::Rel {
                rel: 0.5,
                abs: Length::pt(f64::INFINITY),
            }),
            Value::Length(Length::pt(0.0)),
        ])]);
        let error = call(native_polygon, args).unwrap_err();
        assert_eq!(
            crate::entities::source_result::described(&error[0]),
            "PolygonInfiniteSize"
        );
    }

    #[test]
    fn polygon_rejects_an_infinite_size() {
        let args = Args::positional(vec![vertex(0.0, 0.0), vertex(0.0, f64::INFINITY)]);
        let error = call(native_polygon, args).unwrap_err();
        assert_eq!(
            crate::entities::source_result::described(&error[0]),
            "PolygonInfiniteSize"
        );
    }
}

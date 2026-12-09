//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/shapes/coordinates.md
//! @prompt-hash cfbb370d
//! @layer L1
//! @updated 2026-09-30

use super::*;

/// Extrai um par de coordenadas (x, y) de um `Value::Array` com dois elementos numéricos.
pub(super) fn extract_coordinate(val: &Value) -> Option<(f64, f64)> {
    match val {
        Value::Array(arr) if arr.len() == 2 => {
            let x = coord_component(&arr[0])?;
            let y = coord_component(&arr[1])?;
            Some((x, y))
        }
        _ => None,
    }
}

/// Componente de coordenada de vértice/segmento.
///
/// **P732** — aceita `Length` (paridade vanilla: os vértices de `polygon`
/// são `Rel<Length>`; a componente `em` e `Ratio` ficam scope-out, mesmo
/// precedente de P513 em `curve`) além de `Float`/`Int` em pt (interface
/// cristalina legada, partilhada com `curve`).
pub(super) fn coord_component(val: &Value) -> Option<f64> {
    match val {
        Value::Length(l) => Some(l.abs.to_pt()),
        _ => val.cast_float(),
    }
}

/// Vértice de `polygon`: um `Rel<Length>` por eixo, resolvido no layout.
pub(super) fn extract_vertex(
    val: &Value,
    index: usize,
) -> SourceResult<[crate::entities::rel::Rel<Length>; 2]> {
    let arr = match val {
        Value::Array(a) if a.len() == 2 => a,
        Value::Array(_) => return Err(array_two_items()),
        other => {
            let _ = index;
            return Err(found_diags(Span::detached(), &["array"], other));
        }
    };
    Ok([vertex_component(&arr[0])?, vertex_component(&arr[1])?])
}

pub(super) fn vertex_component(
    val: &Value,
) -> SourceResult<crate::entities::rel::Rel<Length>> {
    match val {
        Value::Length(l) => Ok(crate::entities::rel::Rel { rel: 0.0, abs: *l }),
        Value::Ratio(ratio) => {
            Ok(crate::entities::rel::Rel { rel: ratio.0, abs: Length::ZERO })
        }
        Value::Relative(relative) => Ok(*relative),
        other => Err(found_diags(Span::detached(), &["relative length"], other)),
    }
}

/// ``array must contain exactly two items`` with the language's axes hint.
pub(super) fn array_two_items() -> Vec<SourceDiagnostic> {
    key_diags(Span::detached(), MessageKey::ArrayTwoItems, vec![])
        .into_iter()
        .map(|diagnostic| {
            diagnostic.with_hint(Message::new(MessageKey::ArrayAxesHint, vec![]))
        })
        .collect()
}

/// Extrai um `CurvePoint` de um `Value::Array` de 2 elementos.
///
/// Aceita `Value::Length`, `Value::Float` ou `Value::Int` (este último
/// convertido para pt). `Value::Relative`/`Ratio` ficam fora do scope
/// minimal do Passo 513.
pub(super) fn extract_curve_point(
    val: &Value,
    fn_name: &str,
    arg_name: &str,
) -> SourceResult<CurvePoint> {
    let arr = match val {
        Value::Array(a) if a.len() == 2 => a,
        Value::Array(_) => return Err(array_two_items()),
        other => return Err(found_diags(Span::detached(), &["array"], other)),
    };

    let x = extract_curve_length(&arr[0], fn_name, arg_name, "x")?;
    let y = extract_curve_length(&arr[1], fn_name, arg_name, "y")?;
    Ok(CurvePoint { x, y })
}

pub(super) fn extract_curve_length(
    val: &Value,
    fn_name: &str,
    arg_name: &str,
    coord: &str,
) -> SourceResult<Length> {
    match val {
        Value::Length(l) => Ok(*l),
        Value::Float(f) => Ok(Length::pt(*f)),
        Value::Int(i) => Ok(Length::pt(*i as f64)),
        Value::Relative(r) => Ok(r.abs),
        Value::Ratio(_) => Ok(Length::ZERO),
        other => {
            let _ = (fn_name, arg_name, coord);
            Err(found_diags(Span::detached(), &["relative length"], other))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_shape_behavior() {
        assert_eq!(
            extract_coordinate(&Value::Array(vec![Value::Int(2), Value::Float(3.0)])),
            Some((2.0, 3.0))
        );
    }

    #[test]
    fn polygon_vertex_keeps_relative_and_em_components() {
        use crate::entities::layout_types::Ratio;
        use crate::entities::rel::Rel;
        let mixed = Rel { rel: 0.1, abs: Length::em(1.0) };
        let vertex = Value::Array(vec![Value::Ratio(Ratio(0.5)), Value::Relative(mixed)]);
        assert_eq!(
            extract_vertex(&vertex, 0).unwrap(),
            [Rel { rel: 0.5, abs: Length::ZERO }, mixed]
        );
        let absolute = Value::Array(vec![
            Value::Length(Length::pt(2.0)),
            Value::Length(Length::em(3.0)),
        ]);
        assert_eq!(
            extract_vertex(&absolute, 1).unwrap(),
            [
                Rel { rel: 0.0, abs: Length::pt(2.0) },
                Rel { rel: 0.0, abs: Length::em(3.0) }
            ]
        );
    }
}

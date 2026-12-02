//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/color/alpha.md
//! @prompt-hash 1060fb19
//! @layer L1
//! @updated 2026-09-30

use super::*;

/// **P744** — `color.transparentize(col, factor)` → Color com alpha reduzido.
pub(crate) fn native_color_transparentize(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    if let Some(key) = args.named.keys().next() {
        return Err(unexpected_named_diags(Span::detached(), key));
    }
    match args.items.as_slice() {
        [col, factor] => {
            let c = extract_color_arg(col, "color.transparentize", "col")?;
            let f = extract_ratio_arg(factor, "color.transparentize", "factor")?;
            if matches!(&c, Color::Spot(_)) {
                return Err(key_diags(Span::detached(), MessageKey::SpotNoAlpha, vec![]));
            }
            match c.transparentize(f) {
                Some(t) => Ok(Value::Color(t)),
                None => Err(vec![key_diag(Span::detached(), MessageKey::CmykNoAlpha, vec![])]),
            }
        }
        _ => Err(arity_diags(
            Span::detached(),
            args.items.len(),
            &["self", "scale"],
        )),
    }
}

/// **P744** — `color.opacify(col, factor)` → Color com alpha aumentado.
pub(crate) fn native_color_opacify(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    if let Some(key) = args.named.keys().next() {
        return Err(unexpected_named_diags(Span::detached(), key));
    }
    match args.items.as_slice() {
        [col, factor] => {
            let c = extract_color_arg(col, "color.opacify", "col")?;
            let f = extract_ratio_arg(factor, "color.opacify", "factor")?;
            if matches!(&c, Color::Spot(_)) {
                return Err(key_diags(Span::detached(), MessageKey::SpotNoAlpha, vec![]));
            }
            match c.opacify(f) {
                Some(o) => Ok(Value::Color(o)),
                None => Err(vec![key_diag(Span::detached(), MessageKey::CmykNoAlpha, vec![])]),
            }
        }
        _ => Err(arity_diags(
            Span::detached(),
            args.items.len(),
            &["self", "scale"],
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::super::atomization_test_support::call;
    use super::*;

    #[test]
    fn preserves_color_behavior() {
        let args = Args::positional(vec![
            Value::Color(Color::rgb(255, 0, 0)),
            Value::Float(0.2),
        ]);
        assert!(matches!(
            call(native_color_transparentize, args).unwrap(),
            Value::Color(_)
        ));
    }
}

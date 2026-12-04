//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/layout/stack.md
//! @prompt-hash 6faa20bd
//! @layer L1
//! @updated 2026-09-30
//!
//! Comportamento de `stdlib/layout::stack`.

use super::*;

/// Coage `Value::Dir` para `Dir` (`ltr`/`rtl`/`ttb`/`btt`).
/// Rejeita strings, tal como o vanilla (`expected direction, found string`).
pub(crate) fn extract_dir(value: &Value) -> SourceResult<Dir> {
    match value {
        Value::Dir(d) => Ok(*d),
        other => Err(found_diags(Span::detached(), &["direction"], other)),
    }
}

/// `stack(dir: ttb, spacing: ?, ..children)` → `Content::Stack`.
///
/// **Atributos** (Fase 2 per ADR-0054 graded; **último sub-passo Fase 2**;
/// atinge target 72% Layout):
/// - `children` variádicos posicionais (Content ou Str).
/// - `dir: direction` (`ltr`/`rtl`/`ttb`/`btt`); default `ttb`.
/// - `spacing: Length`; default `None` (zero).
///
/// Sem atributos vanilla scope-out (vanilla stack tem apenas estes 3).
pub fn native_stack(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    let mut dir: Dir = Dir::default(); // TTB
    let mut spacing: Option<Length> = None;
    let mut spacing_fr: Option<f64> = None;

    for (key, value) in args.named.iter() {
        match key.as_str() {
            "dir" => dir = extract_dir(value)?,
            "spacing" => match value {
                Value::None => spacing = None,
                Value::Fraction(fr) => spacing_fr = Some(*fr),
                Value::Length(_) | Value::Ratio(_) | Value::Relative(_) => {
                    spacing = extract_length(value)
                }
                other => {
                    return Err(found_diags(
                        args.span,
                        &["relative length", "fraction", "none"],
                        other,
                    ))
                }
            },
            other => return Err(unexpected_named_diags(args.span, other)),
        }
    }

    let mut children: Vec<Content> = Vec::with_capacity(args.items.len());
    let mut deferred = false;
    for v in args.items.iter() {
        let child = match v {
            Value::Content(c) => c.clone(),
            Value::Str(s) => Content::text(s.as_str()),
            Value::Symbol(symbol) => Content::Symbol(symbol.value.clone()),
            Value::None => Content::empty(),
            Value::Fraction(fr) => {
                children.push(Content::h_space_fraction(*fr, false));
                deferred = false;
                continue;
            }
            Value::Length(_) | Value::Ratio(_) | Value::Relative(_) => {
                let amount = extract_length(v).unwrap_or(Length::ZERO);
                children.push(if dir.is_vertical() {
                    Content::v_space(amount, false)
                } else {
                    Content::h_space(amount, false)
                });
                deferred = false;
                continue;
            }
            other => {
                return Err(found_diags(
                    args.span,
                    &["relative length", "fraction", "content"],
                    other,
                ))
            }
        };
        if let (Some(fr), true) = (spacing_fr, deferred) {
            children.push(Content::h_space_fraction(fr, false));
        }
        deferred = true;
        children.push(child);
    }

    Ok(crate::compiler::stdlib::with_given(
        Value::Content(Content::stack(children, dir, spacing)),
        "stack",
        args,
    ))
}

#[cfg(test)]
mod value_cast_parity_tests {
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

    fn evaluate(expression: &str) -> Value {
        crate::compiler::eval::eval_expression(&TestWorld::default(), expression)
            .0
            .unwrap_or_else(|errors| panic!("{expression}: {errors:?}"))
    }

    fn holds(expression: &str) {
        assert_eq!(evaluate(expression), Value::Bool(true), "{expression}");
    }

    #[test]
    fn stack_accepts_fraction_and_relative_spacing() {
        holds("type(stack(dir: ltr, spacing: 1fr, [a], [b])) == content");
        holds("type(stack(dir: ltr, [a], 1fr, [b], 20%, [c], 5pt, sym.dot)) == content");
        holds("type(stack(spacing: none, [a])) == content");
    }
}

//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/eval/math/delimiters.md
//! @prompt-hash 85a533ea
//! @layer L1
//! @updated 2026-10-16

use super::*;

#[allow(clippy::too_many_arguments)]
pub(super) fn apply_syntax_vec_option(
    delim: &mut (char, char),
    align: &mut crate::entities::layout_types::HAlign,
    gap: &mut crate::entities::rel::Rel<crate::entities::layout_types::Length>,
    presence: &mut crate::entities::elements::math_vec::MathVecExplicit,
    name: &str,
    value: &Value,
    span: Span,
    explicit: bool,
) -> SourceResult<()> {
    let type_name = |value: &Value| match value.type_name() {
        "int" => "integer",
        "str" => "string",
        "bool" => "boolean",
        other => other,
    };
    match name {
        "delim" => {
            *delim = crate::compiler::stdlib::math_vec_delim(value, span)?;
            presence.delim |= explicit;
        }
        "align" => {
            let Value::Align(value) = value else {
                return Err(vec![found_name_diag(
                    span,
                    &["alignment"],
                    type_name(value),
                )]);
            };
            let Some(horizontal) = value.h.filter(|_| value.v.is_none()) else {
                return Err(key_diags(
                    span,
                    MessageKey::ExpectedHorizontalAlignment,
                    vec![MessageArg::Text(crate::compiler::eval::repr::repr_value(
                        &Value::Align(*value),
                    ))],
                ));
            };
            *align = horizontal;
            presence.align |= explicit;
        }
        "gap" => {
            *gap = match value {
                Value::Relative(value) => *value,
                Value::Ratio(value) => crate::entities::rel::Rel {
                    rel: value.get(),
                    abs: crate::entities::layout_types::Length::ZERO,
                },
                Value::Length(value) => {
                    crate::entities::rel::Rel { rel: 0.0, abs: *value }
                }
                other => {
                    return Err(vec![found_name_diag(
                        span,
                        &["relative length"],
                        type_name(other),
                    )]);
                }
            };
            presence.gap |= explicit;
        }
        other => {
            return Err(vec![unexpected_named_diag(span, other)]);
        }
    }
    Ok(())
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

    #[test]
    fn math_delimiters_accept_symbols_written_in_math() {
        assert!(matches!(evaluate("$mat(delim: paren.l, 1)$"), Value::Content(_)));
        assert!(matches!(evaluate("$vec(delim: bar.v, a)$"), Value::Content(_)));
        assert!(matches!(evaluate("$cases(delim: bar.v, a)$"), Value::Content(_)));
    }
}

//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/primitives_constructors/decimal.md
//! @prompt-hash 20709902
//! @layer L1
//! @updated 2026-08-23

use super::super::expect_no_named;
use crate::compiler::eval::operators::error_formatting::vanilla_type_name;
use crate::compiler::eval::EvalContext;
use crate::entities::args::Args;
use crate::entities::decimal::Decimal;
use crate::entities::file_id::FileId;
use crate::entities::source_result::{
    Message, MessageArg, MessageKey, SourceDiagnostic, SourceResult,
};
use crate::entities::span::Span;
use crate::entities::value::Value;

/// One keyed error (ADR-0133), at no particular span.
fn fail(key: MessageKey, args: Vec<MessageArg>) -> SourceResult<Value> {
    Err(vec![SourceDiagnostic::error(Span::detached(), Message::new(key, args))])
}

/// `decimal(s)` → `Value::Decimal`.
///
/// Parse a string decimal via `Decimal::from_str`. Rejeita argumentos nomeados
/// e qualquer tipo que não seja `Str`.
pub fn native_decimal(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    expect_no_named(&args.named)?;
    match args.items.as_slice() {
        [Value::Decimal(d)] => Ok(Value::Decimal(*d)),
        [Value::Int(i)] => Ok(Value::Decimal(Decimal::from_i64(*i))),
        [Value::Bool(b)] => Ok(Value::Decimal(Decimal::from_i64(i64::from(*b)))),
        [Value::Float(f)] => match Decimal::from_f64_retain(*f) {
            Some(d) => Ok(Value::Decimal(d)),
            None => fail(
                MessageKey::FloatNotValidDecimal,
                vec![MessageArg::Repr(crate::compiler::eval::repr::repr_value(
                    &Value::Float(*f),
                ))],
            ),
        },
        [Value::Str(s)] => match Decimal::from_str(&s.replace("\u{2212}", "-")) {
            Some(d) => Ok(Value::Decimal(d)),
            None => {
                fail(MessageKey::InvalidDecimal, vec![MessageArg::Text(s.to_string())])
            }
        },
        [other] => fail(
            MessageKey::ExpectedFound,
            vec![
                MessageArg::Types(vec![
                    "decimal".into(),
                    "integer".into(),
                    "boolean".into(),
                    "float".into(),
                    "string".into(),
                ]),
                MessageArg::Type(vanilla_type_name(other).to_string()),
            ],
        ),
        [] => fail(MessageKey::MissingArgument, vec![MessageArg::Name("value".into())]),
        _ => fail(MessageKey::UnexpectedArgument, vec![]),
    }
}

#[cfg(test)]
mod tests {
    use super::super::test_support::*;
    use super::*;
    #[test]
    fn decimal_valid() {
        let v = native_decimal(
            &mut ctx(),
            &p(vec![Value::Str("1.23".into())]),
            &null_world(),
            test_file_id(),
        )
        .unwrap();
        assert_eq!(v, Value::Decimal(Decimal::from_str("1.23").unwrap()));
    }

    #[test]
    fn decimal_invalid_string() {
        assert!(native_decimal(
            &mut ctx(),
            &p(vec![Value::Str("abc".into())]),
            &null_world(),
            test_file_id()
        )
        .is_err());
    }

    #[test]
    fn decimal_wrong_type() {
        assert!(native_decimal(
            &mut ctx(),
            &p(vec![Value::Auto]),
            &null_world(),
            test_file_id()
        )
        .is_err());
    }

    #[test]
    fn decimal_too_many_args() {
        assert!(native_decimal(
            &mut ctx(),
            &p(vec![Value::Str("1.5".into()), Value::Str("2.0".into())]),
            &null_world(),
            test_file_id()
        )
        .is_err());
    }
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
    fn decimal_constructor_accepts_numbers_booleans_and_decimals() {
        holds("decimal(10) == decimal(\"10.0\")");
        holds("decimal(true) == decimal(\"1\")");
        holds("decimal(decimal(3)) == decimal(\"3\")");
        holds("decimal({ 3.141592653 }) == decimal(\"3.141592653000000012752934707\")");
    }
}

//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/primitives_constructors/decimal.md
//! @prompt-hash 1332b742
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
        [Value::Str(s)] => match Decimal::from_str(s) {
            Some(d) => Ok(Value::Decimal(d)),
            None => {
                fail(MessageKey::InvalidDecimal, vec![MessageArg::Text(s.to_string())])
            }
        },
        [other] => fail(
            MessageKey::ExpectedFound,
            vec![
                MessageArg::Types(vec!["string".into()]),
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
            &p(vec![Value::Int(1)]),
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

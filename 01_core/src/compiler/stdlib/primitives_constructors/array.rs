//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/primitives_constructors/array.md
//! @prompt-hash a32c6b8d
//! @layer L1
//! @updated 2026-09-10

use crate::compiler::eval::EvalContext;
use crate::contracts::world::World;
use crate::entities::args::Args;
use crate::entities::file_id::FileId;
use crate::entities::source_result::{
    Message, MessageArg, MessageKey, SourceDiagnostic, SourceResult,
};
use crate::entities::value::Value;

/// Narrow Bytes conversion; the dispatcher retains all other Array routes.
pub(crate) fn native_array_bytes(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn World,
    _current_file: FileId,
) -> SourceResult<Value> {
    let value_span = args
        .occurrence_sequence()
        .into_iter()
        .find(|arg| arg.name.is_none())
        .map(|arg| arg.span)
        .filter(|span| !span.is_detached())
        .unwrap_or(args.span);
    let mut remaining = args.clone();
    let Some(value) = remaining.remove_positional(0) else {
        let message = if remaining.named.contains_key("value") {
            Message::new(
                MessageKey::PositionalNamed,
                vec![MessageArg::Name("value".into())],
            )
        } else {
            Message::new(
                MessageKey::MissingArgument,
                vec![MessageArg::Name("value".into())],
            )
        };
        return Err(vec![SourceDiagnostic::error(args.span, message)]);
    };
    if let Some(arg) = remaining.occurrence_sequence().first() {
        let message = match &arg.name {
            Some(name) => Message::new(
                MessageKey::UnexpectedNamedArgument,
                vec![MessageArg::Name(name.to_string())],
            ),
            None => Message::new(MessageKey::UnexpectedArgument, vec![]),
        };
        let span = if arg.span.is_detached() { args.span } else { arg.span };
        return Err(vec![SourceDiagnostic::error(span, message)]);
    }
    match value {
        Value::Bytes(bytes) => Ok(Value::Array(
            bytes
                .as_slice()
                .iter()
                .map(|byte| Value::Int(i64::from(*byte)))
                .collect(),
        )),
        Value::Array(items) => Ok(Value::Array(items)),
        Value::Version(version) => Ok(Value::Array(
            version
                .components
                .iter()
                .map(|component| Value::Int(*component as i64))
                .collect(),
        )),
        other => Err(crate::compiler::stdlib::found_diags(
            value_span,
            &["array", "bytes", "version"],
            &other,
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::super::test_support::null_world;
    use crate::compiler::eval::eval_expression;
    use crate::entities::value::Value;

    #[test]
    fn p1339_array_bytes_preserves_unsigned_order_and_empty() {
        let world = null_world();
        for (expression, expected) in [
            ("array(bytes(()))", vec![]),
            ("array(bytes((255, 0, 128, 127, 255)))", vec![255, 0, 128, 127, 255]),
            ("{ let convert = array; convert(bytes((1, 255))) }", vec![1, 255]),
            ("array(..(bytes((0, 255)),))", vec![0, 255]),
        ] {
            let (result, _) = eval_expression(&world, expression);
            let Value::Array(values) =
                result.unwrap_or_else(|e| panic!("{expression}: {e:?}"))
            else {
                panic!("{expression}: expected Array");
            };
            assert_eq!(values.len(), expected.len(), "{expression}");
            for (actual, expected) in values.iter().zip(expected) {
                assert!(
                    matches!(actual, Value::Int(value) if *value == expected),
                    "{expression}: {actual:?}"
                );
            }
        }
    }

    #[test]
    fn p1339_array_bytes_rejects_surplus() {
        let world = null_world();
        for (expression, message) in [
            ("array(bytes((1,)), 2)", "UnexpectedArgument"),
            ("array(bytes((1,)), extra: 2)", "UnexpectedNamedArgument(extra)"),
        ] {
            let (result, _) = eval_expression(&world, expression);
            let errors = result.expect_err(expression);
            assert_eq!(
                crate::compiler::stdlib::calc::described(&errors[0]),
                message,
                "{expression}"
            );
        }
    }

    #[test]
    fn p1339_array_spread_error_preserves_call_trace() {
        use crate::entities::source_result::Tracepoint;
        let world = null_world();
        let (result, _) = eval_expression(
            &world,
            "{ let a = arguments(bytes((1,)), other: 2); array(..a) }",
        );
        let errors = result.expect_err("spread surplus must fail");
        assert_eq!(
            crate::compiler::stdlib::calc::described(&errors[0]),
            "UnexpectedNamedArgument(other)"
        );
        assert_eq!(errors[0].trace.len(), 1);
        assert_eq!(errors[0].trace[0].v, Tracepoint::Call(Some("array".into())));
    }

    #[test]
    fn script_evaluation_array_constructor_conversions() {
        let world = null_world();
        for (expression, expected) in [
            ("array((1, 2))", vec![1, 2]),
            ("array(version(1, 2))", vec![1, 2]),
            ("array(version())", vec![]),
        ] {
            let (result, _) = eval_expression(&world, expression);
            let Value::Array(values) =
                result.unwrap_or_else(|e| panic!("{expression}: {e:?}"))
            else {
                panic!("{expression}: expected Array");
            };
            assert_eq!(values, expected.into_iter().map(Value::Int).collect::<Vec<_>>());
        }
        for (expression, message) in [
            ("array()", "MissingArgument(value)"),
            ("array(value: bytes((1,)))", "PositionalNamed(value)"),
            ("array(1)", "ExpectedFound(array|bytes|version, integer)"),
        ] {
            let (result, _) = eval_expression(&world, expression);
            let errors = result.expect_err(expression);
            assert_eq!(
                crate::compiler::stdlib::calc::described(&errors[0]),
                message,
                "{expression}"
            );
        }
    }
}

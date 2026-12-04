//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/foundations/regex_constructor.md
//! @prompt-hash cecb771b
//! @layer L1
//! @updated 2026-08-23

use crate::compiler::eval::operators::error_formatting::vanilla_type_name;
use crate::compiler::eval::EvalContext;
use crate::compiler::stdlib::expect_no_named;
use crate::entities::args::Args;
use crate::entities::file_id::FileId;
use crate::entities::regex::Regex;
use crate::entities::source_result::{
    Message, MessageArg, MessageKey, SourceDiagnostic, SourceResult,
};
use crate::entities::value::Value;

/// `regex(pattern)` → `Value::Regex`.
pub fn native_regex(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    expect_no_named(&args.named)?;
    match args.items.as_slice() {
        [Value::Str(pattern)] => match Regex::new(pattern.as_str()) {
            Ok(re) => Ok(Value::Regex(re)),
            Err(e) => Err(vec![SourceDiagnostic::error(
                args.span,
                Message::new(
                    MessageKey::External,
                    vec![MessageArg::External(e.text().to_string())],
                ),
            )]),
        },
        [other] => Err(vec![SourceDiagnostic::error(
            args.span,
            Message::new(
                MessageKey::ExpectedFound,
                vec![
                    MessageArg::Types(vec!["string".into()]),
                    MessageArg::Type(vanilla_type_name(other).to_string()),
                ],
            ),
        )]),
        [] => Err(vec![SourceDiagnostic::error(
            args.span,
            Message::new(
                MessageKey::MissingArgument,
                vec![MessageArg::Name("regex".into())],
            ),
        )]),
        _ => Err(vec![SourceDiagnostic::error(
            args.span,
            Message::new(MessageKey::UnexpectedArgument, vec![]),
        )]),
    }
}

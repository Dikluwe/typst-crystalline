//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/foundations/path.md
//! @prompt-hash df98eb52
//! @layer L1
//! @updated 2026-08-24

use crate::compiler::eval::EvalContext;
use crate::compiler::eval::operators::error_formatting::vanilla_type_name;
use crate::compiler::stdlib::{expect_no_named, external_diags, found_diags};
use crate::contracts::world::World;
use crate::entities::args::Args;
use crate::entities::file_id::FileId;
use crate::entities::source_result::{
    Message, MessageArg, MessageKey, SourceDiagnostic, SourceResult,
};
use crate::entities::span::Span;
use crate::entities::value::Value;

/// Resolves a `path` or `string` value to a rooted path. Errors are keyed
/// (ADR-0133) at no particular span; the world's own error text is external.
pub fn resolve_path_value(
    value: &Value,
    world: &dyn World,
    current_file: FileId,
) -> SourceResult<crate::entities::path::RootedPath> {
    match value {
        Value::Path(path) => Ok(path.clone()),
        Value::Str(path) => world
            .resolve_path(current_file, path)
            .map_err(|message| external_diags(Span::detached(), message)),
        other => Err(found_diags(Span::detached(), &["path", "string"], other)),
    }
}

/// Reads the bytes a `path` or `string` value names; see [`resolve_path_value`].
pub fn read_path_value(
    value: &Value,
    world: &dyn World,
    current_file: FileId,
) -> SourceResult<(crate::entities::path::RootedPath, std::sync::Arc<Vec<u8>>)> {
    let path = resolve_path_value(value, world, current_file)?;
    let bytes = world
        .read_path(&path)
        .map_err(|message| external_diags(Span::detached(), message))?;
    Ok((path, bytes))
}

pub fn native_path(
    _ctx: &mut EvalContext,
    args: &Args,
    world: &dyn World,
    current_file: FileId,
) -> SourceResult<Value> {
    expect_no_named(&args.named)?;
    let value = match args.items.as_slice() {
        [value] => value,
        [] => {
            return Err(vec![SourceDiagnostic::error_key(
                Span::detached(),
                Message::new(MessageKey::MissingArgument, vec![MessageArg::Name("path".into())]),
            )])
        }
        _ => {
            return Err(vec![SourceDiagnostic::error_key(
                Span::detached(),
                Message::new(MessageKey::UnexpectedArgument, vec![]),
            )])
        }
    };
    match value {
        Value::Path(path) => Ok(Value::Path(path.clone())),
        Value::Str(path) => world.resolve_path(current_file, path).map(Value::Path).map_err(
            |message| {
                vec![SourceDiagnostic::error_key(
                    Span::detached(),
                    Message::new(MessageKey::External, vec![MessageArg::External(message)]),
                )]
            },
        ),
        other => Err(vec![SourceDiagnostic::error_key(
            Span::detached(),
            Message::new(
                MessageKey::ExpectedFound,
                vec![
                    MessageArg::Types(vec!["path".into(), "string".into()]),
                    MessageArg::Type(vanilla_type_name(other).to_string()),
                ],
            ),
        )]),
    }
}

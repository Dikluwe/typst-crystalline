//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/primitives_constructors/version.md
//! @prompt-hash 8253fa4e
//! @layer L1
//! @updated 2026-08-23

use crate::compiler::eval::operators::error_formatting::vanilla_type_name;
use crate::compiler::eval::EvalContext;
use crate::entities::args::{ArgOccurrence, Args};
use crate::entities::file_id::FileId;
use crate::entities::source_result::{
    Message, MessageArg, MessageKey, SourceDiagnostic, SourceResult,
};
use crate::entities::span::Span;
use crate::entities::value::Value;
use crate::entities::version::Version;
use std::sync::Arc;

fn version_required(args: &mut Args, name: &str) -> SourceResult<ArgOccurrence> {
    let occurrences = args.occurrence_sequence();
    if let Some(arg) = occurrences.iter().find(|arg| arg.name.is_none()) {
        let arg = arg.clone();
        args.remove_positional(0);
        return Ok(arg);
    }
    if let Some(arg) = occurrences.iter().find(|arg| arg.name.as_deref() == Some(name)) {
        return Err(vec![SourceDiagnostic::error(
            version_anchor(arg.span, args.span),
            Message::new(
                MessageKey::PositionalNamed,
                vec![MessageArg::Name(name.into())],
            ),
        )
        .with_hint(Message::new(
            MessageKey::TryRemovingName,
            vec![MessageArg::Name(name.into())],
        ))]);
    }
    fail(args.span, MessageKey::MissingArgument, vec![MessageArg::Name(name.into())])
}

/// One keyed error (ADR-0133) at `span`.
fn fail<T>(span: Span, key: MessageKey, args: Vec<MessageArg>) -> SourceResult<T> {
    Err(vec![SourceDiagnostic::error(span, Message::new(key, args))])
}

/// `expected {accepted}, found {type of found}` at `span`.
fn expected_found<T>(span: Span, accepted: &[&str], found: &Value) -> SourceResult<T> {
    fail(
        span,
        MessageKey::ExpectedFound,
        vec![
            MessageArg::Types(accepted.iter().map(|name| name.to_string()).collect()),
            MessageArg::Type(vanilla_type_name(found).to_string()),
        ],
    )
}

fn version_anchor(span: Span, fallback: Span) -> Span {
    if span.is_detached() {
        fallback
    } else {
        span
    }
}

fn native_version_at(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    let mut args = args.clone();
    let receiver = version_required(&mut args, "self")?;
    let Value::Version(version) = receiver.value else {
        return expected_found(
            version_anchor(receiver.value_span, args.span),
            &["version"],
            &receiver.value,
        );
    };
    let arg = version_required(&mut args, "index")?;
    let Value::Int(index) = arg.value else {
        return expected_found(
            version_anchor(arg.value_span, args.span),
            &["integer"],
            &arg.value,
        );
    };
    if let Some(arg) = args.occurrence_sequence().first() {
        let message = match &arg.name {
            Some(name) => Message::new(
                MessageKey::UnexpectedNamedArgument,
                vec![MessageArg::Name(name.to_string())],
            ),
            None => Message::new(MessageKey::UnexpectedArgument, vec![]),
        };
        return Err(vec![SourceDiagnostic::error(
            version_anchor(arg.span, args.span),
            message,
        )]);
    }
    version
        .at(index)
        .map(Value::Int)
        .map_err(|message| vec![SourceDiagnostic::error(args.span, message)])
}

pub(crate) fn version_type_field(field: &str) -> Option<Value> {
    (field == "at").then(|| {
        Value::Func(crate::entities::func::Func::native("at", native_version_at))
    })
}

pub(crate) fn dispatch_version_method(
    receiver: &Version,
    method: &str,
    args: Args,
    ctx: &mut EvalContext,
    world: &dyn crate::contracts::world::World,
    current_file: FileId,
) -> SourceResult<Value> {
    let mut occurrences = args.occurrence_sequence();
    occurrences.insert(
        0,
        ArgOccurrence {
            name: None,
            value: Value::Version(Arc::new(receiver.clone())),
            span: Span::detached(),
            value_span: Span::detached(),
        },
    );
    let args = Args::from_occurrences(args.span, occurrences);
    match method {
        "at" => native_version_at(ctx, &args, world, current_file),
        _ => unreachable!("dispatch_version_method called for unknown method"),
    }
}

/// `unexpected argument: {name}` for the first named argument.
fn named_error(args: &Args) -> SourceResult<Value> {
    let name = args
        .named
        .keys()
        .next()
        .map(|name| name.to_string())
        .unwrap_or_default();
    fail(
        Span::detached(),
        MessageKey::UnexpectedNamedArgument,
        vec![MessageArg::Name(name)],
    )
}

/// Sem `pre`/`build` (não existem no Typst — ver P684); argumentos nomeados são erro.
/// `version(...)` → `Value::Version`.
///
/// Formas suportadas:
/// 1. String posicional (compatibilidade P403): `version("1.2.3")` — só inteiros.
/// 2. Componentes posicionais, qualquer número: `version(1, 2, 3)`,
///    `version(1, 2, 3, 4, 5)`.
/// 3. Array de componentes (P682): `version((1, 2, 3))`, `version((1, 2, 3, 4, 5))`.
pub fn native_version(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    fn as_nonneg_int(v: &Value, accepted: &[&str]) -> SourceResult<u64> {
        match v {
            Value::Int(i) if *i < 0 => {
                fail(Span::detached(), MessageKey::NumberMustBeAtLeastZero, vec![])
            }
            Value::Int(i) => Ok(*i as u64),
            other => expected_found(Span::detached(), accepted, other),
        }
    }

    // Forma string (P403): único arg posicional Str (sem named args).
    if args.items.len() == 1
        && matches!(args.items[0], Value::Str(_))
        && args.named.is_empty()
    {
        return match args.items.as_slice() {
            [Value::Str(s)] => match Version::from_str(s) {
                Some(v) => Ok(Value::Version(Arc::new(v))),
                None => fail(
                    Span::detached(),
                    MessageKey::InvalidVersionString,
                    vec![MessageArg::Text(s.to_string())],
                ),
            },
            _ => unreachable!(),
        };
    }

    // Mistura inválida: string posicional com named args.
    if args.items.len() == 1
        && matches!(args.items[0], Value::Str(_))
        && !args.named.is_empty()
    {
        return named_error(args);
    }

    // Nas formas de componentes (posicional ou array) o vanilla não aceita
    // argumentos nomeados (`pre`/`build` não existem — P684).
    if !args.named.is_empty() {
        return named_error(args);
    }

    let mut components = Vec::with_capacity(args.items.len());
    for v in args.items.iter() {
        match v {
            Value::Array(items) => {
                for item in items.iter() {
                    components.push(as_nonneg_int(item, &["integer"])?);
                }
            }
            other => components.push(as_nonneg_int(other, &["integer", "array"])?),
        }
    }

    Ok(Value::Version(Arc::new(Version::from_components(components))))
}

#[cfg(test)]
mod tests {
    use super::super::test_support::*;
    use super::super::{native_decimal, native_duration};
    use super::*;
    #[test]
    fn p1339_version_static_at_and_closed_bound_arguments() {
        use crate::compiler::eval::eval_expression;
        let world = null_world();
        for (expression, expected) in [
            ("version.at(version(1,2,0),-1)", Value::Int(0)),
            ("version.at(version(1,2,3),-3)", Value::Int(1)),
            ("version.at(version(),9223372036854775807)", Value::Int(0)),
        ] {
            let (result, _) = eval_expression(&world, expression);
            assert_eq!(result.unwrap(), expected, "{expression}");
        }
        for (expression, message) in [
            ("version.at(version())", "MissingArgument(index)"),
            ("version.at(version(),-1)", "VersionComponentOutOfBounds(-1, 0)"),
            ("version.at(version(1),index:0)", "PositionalNamed(index)"),
            ("version(1).at(0,other:1)", "UnexpectedNamedArgument(other)"),
            ("version.at(version(1),0.0)", "ExpectedFound(integer, float)"),
        ] {
            let (result, _) = eval_expression(&world, expression);
            assert_eq!(
                crate::compiler::stdlib::calc::described(&result.unwrap_err()[0]),
                message,
                "{expression}"
            );
        }
    }

    #[test]
    fn version_valid() {
        let v = native_version(
            &mut ctx(),
            &p(vec![Value::Str("1.2.3".into())]),
            &null_world(),
            test_file_id(),
        )
        .unwrap();
        assert_eq!(v, Value::Version(Arc::new(Version::new(1, 2, 3))));
    }

    #[test]
    fn version_string_arbitrary_components() {
        let v = native_version(
            &mut ctx(),
            &p(vec![Value::Str("1.2.3.4.5".into())]),
            &null_world(),
            test_file_id(),
        )
        .unwrap();
        assert_eq!(
            v,
            Value::Version(Arc::new(Version::from_components(vec![1, 2, 3, 4, 5])))
        );
    }

    #[test]
    fn version_string_rejects_pre_build() {
        // P684 — `pre`/`build` textuais não existem no Typst: string com '-'/'+' é inválida.
        assert!(native_version(
            &mut ctx(),
            &p(vec![Value::Str("1.2.3-alpha.1".into())]),
            &null_world(),
            test_file_id()
        )
        .is_err());
        assert!(native_version(
            &mut ctx(),
            &p(vec![Value::Str("1.2.3+build.2".into())]),
            &null_world(),
            test_file_id()
        )
        .is_err());
    }

    #[test]
    fn version_invalid() {
        assert!(native_version(
            &mut ctx(),
            &p(vec![Value::Str("invalid".into())]),
            &null_world(),
            test_file_id()
        )
        .is_err());
    }

    // ── P406/P684 — constructor version: componentes arbitrários, sem pre/build ─

    #[test]
    fn version_vanilla_basic() {
        let v = native_version(
            &mut ctx(),
            &p(vec![Value::Int(1), Value::Int(2), Value::Int(3)]),
            &null_world(),
            test_file_id(),
        )
        .unwrap();
        assert_eq!(v, Value::Version(Arc::new(Version::new(1, 2, 3))));
    }

    #[test]
    fn version_vanilla_zero() {
        let v = native_version(
            &mut ctx(),
            &p(vec![Value::Int(0), Value::Int(0), Value::Int(0)]),
            &null_world(),
            test_file_id(),
        )
        .unwrap();
        assert_eq!(v, Value::Version(Arc::new(Version::new(0, 0, 0))));
    }

    #[test]
    fn version_single_component() {
        // P684 — qualquer número (≥ 0) de componentes é válido.
        let v = native_version(
            &mut ctx(),
            &p(vec![Value::Int(1)]),
            &null_world(),
            test_file_id(),
        )
        .unwrap();
        assert_eq!(v, Value::Version(Arc::new(Version::from_components(vec![1]))));
    }

    #[test]
    fn version_two_components() {
        let v = native_version(
            &mut ctx(),
            &p(vec![Value::Int(1), Value::Int(2)]),
            &null_world(),
            test_file_id(),
        )
        .unwrap();
        assert_eq!(v, Value::Version(Arc::new(Version::from_components(vec![1, 2]))));
    }

    #[test]
    fn version_arbitrary_components() {
        let v = native_version(
            &mut ctx(),
            &p(vec![
                Value::Int(1),
                Value::Int(2),
                Value::Int(3),
                Value::Int(4),
                Value::Int(5),
            ]),
            &null_world(),
            test_file_id(),
        )
        .unwrap();
        assert_eq!(
            v,
            Value::Version(Arc::new(Version::from_components(vec![1, 2, 3, 4, 5])))
        );
    }

    #[test]
    fn version_empty() {
        let v = native_version(&mut ctx(), &p(vec![]), &null_world(), test_file_id())
            .unwrap();
        assert_eq!(v, Value::Version(Arc::new(Version::default())));
    }

    #[test]
    fn version_eq_zero_pad() {
        let a = native_version(
            &mut ctx(),
            &p(vec![Value::Int(1), Value::Int(2), Value::Int(3)]),
            &null_world(),
            test_file_id(),
        )
        .unwrap();
        let b = native_version(
            &mut ctx(),
            &p(vec![Value::Int(1), Value::Int(2), Value::Int(3), Value::Int(0)]),
            &null_world(),
            test_file_id(),
        )
        .unwrap();
        assert_eq!(a, b);
    }

    #[test]
    fn version_named_rejected() {
        // P684 — `version(1, 2, 3, pre: "alpha")` é erro (argumento desconhecido).
        let mut args =
            Args::positional(vec![Value::Int(1), Value::Int(2), Value::Int(3)]);
        args.named.insert("pre".into(), Value::Str("alpha".into()));
        assert!(native_version(&mut ctx(), &args, &null_world(), test_file_id()).is_err());
    }

    #[test]
    fn version_fourth_positional_string_rejected() {
        // P684 — `version(1, 2, 3, "alpha.1")` é erro (4º posicional tem de ser Int).
        assert!(native_version(
            &mut ctx(),
            &p(vec![
                Value::Int(1),
                Value::Int(2),
                Value::Int(3),
                Value::Str("alpha.1".into())
            ]),
            &null_world(),
            test_file_id()
        )
        .is_err());
    }

    #[test]
    fn version_vanilla_negative_major() {
        assert!(native_version(
            &mut ctx(),
            &p(vec![Value::Int(-1), Value::Int(2), Value::Int(3)]),
            &null_world(),
            test_file_id()
        )
        .is_err());
    }

    #[test]
    fn version_vanilla_negative_minor() {
        assert!(native_version(
            &mut ctx(),
            &p(vec![Value::Int(1), Value::Int(-2), Value::Int(3)]),
            &null_world(),
            test_file_id()
        )
        .is_err());
    }

    #[test]
    fn version_vanilla_negative_patch() {
        assert!(native_version(
            &mut ctx(),
            &p(vec![Value::Int(1), Value::Int(2), Value::Int(-3)]),
            &null_world(),
            test_file_id()
        )
        .is_err());
    }

    // ── P682/P684 — constructor version forma array (componentes arbitrários) ─

    #[test]
    fn version_array_basic() {
        let v = native_version(
            &mut ctx(),
            &p(vec![Value::Array(vec![Value::Int(0), Value::Int(2), Value::Int(2)])]),
            &null_world(),
            test_file_id(),
        )
        .unwrap();
        assert_eq!(v, Value::Version(Arc::new(Version::new(0, 2, 2))));
    }

    #[test]
    fn version_array_equivale_posicional() {
        let pos = native_version(
            &mut ctx(),
            &p(vec![Value::Int(1), Value::Int(2), Value::Int(3)]),
            &null_world(),
            test_file_id(),
        )
        .unwrap();
        let arr = native_version(
            &mut ctx(),
            &p(vec![Value::Array(vec![Value::Int(1), Value::Int(2), Value::Int(3)])]),
            &null_world(),
            test_file_id(),
        )
        .unwrap();
        assert_eq!(pos, arr);
    }

    #[test]
    fn version_array_arbitrary() {
        let v = native_version(
            &mut ctx(),
            &p(vec![Value::Array(vec![
                Value::Int(1),
                Value::Int(2),
                Value::Int(3),
                Value::Int(4),
                Value::Int(5),
            ])]),
            &null_world(),
            test_file_id(),
        )
        .unwrap();
        assert_eq!(
            v,
            Value::Version(Arc::new(Version::from_components(vec![1, 2, 3, 4, 5])))
        );
    }

    #[test]
    fn version_array_non_int() {
        assert!(native_version(
            &mut ctx(),
            &p(vec![Value::Array(vec![
                Value::Int(1),
                Value::Str("x".into()),
                Value::Int(3)
            ])]),
            &null_world(),
            test_file_id()
        )
        .is_err());
    }

    #[test]
    fn version_array_named_rejected() {
        let mut args = Args::positional(vec![Value::Array(vec![
            Value::Int(1),
            Value::Int(2),
            Value::Int(3),
        ])]);
        args.named.insert("pre".into(), Value::Str("alpha".into()));
        assert!(native_version(&mut ctx(), &args, &null_world(), test_file_id()).is_err());
    }

    #[test]
    fn version_string_and_named_mixed() {
        let mut args = Args::positional(vec![Value::Str("1.2.3".into())]);
        args.named.insert("pre".into(), Value::Str("alpha".into()));
        assert!(native_version(&mut ctx(), &args, &null_world(), test_file_id()).is_err());
    }

    #[test]
    fn named_arg_rejected() {
        let mut args = Args::positional(vec![Value::Str("1.5".into())]);
        args.named.insert("extra".into(), Value::Bool(true));
        assert!(native_decimal(&mut ctx(), &args, &null_world(), test_file_id()).is_err());
        assert!(
            native_duration(&mut ctx(), &args, &null_world(), test_file_id()).is_err()
        );
        assert!(native_version(&mut ctx(), &args, &null_world(), test_file_id()).is_err());
    }
}

#[cfg(test)]
mod script_evaluation_parity_tests {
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

    fn holds(expression: &str) {
        let (result, _) =
            crate::compiler::eval::eval_expression(&TestWorld::default(), expression);
        assert_eq!(
            result.unwrap_or_else(|errors| panic!("{expression}: {errors:?}")),
            Value::Bool(true),
            "{expression}"
        );
    }

    #[test]
    fn script_evaluation_version_mixed_components() {
        holds(r#"version(1, (2, 3), 4, (5, 6), 7).at(5) == 6"#);
        holds(r#"version((1, 2)).minor == 2"#);
    }
}

//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/foundations/str.md
//! @prompt-hash 0a077fea
//! @layer L1
//! @updated 2026-08-13
//!
//! `str(v)` / `str.from-unicode(codepoint)` / `regex(pattern)`.
//! Fatiado de `foundations.rs` e absorvido `text/regex.rs` no Passo 1032.

use ecow::EcoString;

use crate::compiler::eval::operators::error_formatting::vanilla_type_name;
use crate::compiler::eval::EvalContext;
use crate::entities::args::Args;
use crate::entities::file_id::FileId;
use crate::entities::layout_types::Length;
use crate::entities::source_result::{
    Message, MessageArg, MessageKey, SourceDiagnostic, SourceResult,
};
use crate::entities::span::Span;
use crate::entities::value::Value;

use crate::compiler::stdlib::expect_no_named;

/// One keyed error (ADR-0133), at no particular span.
fn fail<T>(key: MessageKey, args: Vec<MessageArg>) -> SourceResult<T> {
    Err(vec![SourceDiagnostic::error(Span::detached(), Message::new(key, args))])
}

/// `expected {accepted}, found {type of found}`, at no particular span.
fn expected_found<T>(accepted: &[&str], found: &Value) -> SourceResult<T> {
    fail(
        MessageKey::ExpectedFound,
        vec![
            MessageArg::Types(accepted.iter().map(|name| name.to_string()).collect()),
            MessageArg::Type(vanilla_type_name(found).to_string()),
        ],
    )
}

/// The language's report of a wrong number of positional arguments: the
/// first parameter not given when too few, otherwise an unexpected argument.
fn arity_fail<T>(given: usize, names: &[&str]) -> SourceResult<T> {
    match names.get(given) {
        Some(name) => {
            fail(MessageKey::MissingArgument, vec![MessageArg::Name((*name).into())])
        }
        None => fail(MessageKey::UnexpectedArgument, vec![]),
    }
}

/// The types `str` accepts, in the language's order.
const STR_TYPES: &[&str] =
    &["integer", "float", "decimal", "version", "bytes", "label", "type", "string"];

/// `str(v)` → representação textual do valor.
/// P491: `str(int, base: n)` converte inteiro para base 2–36.
/// P501: `str.from-unicode(codepoint)` constrói carácter a partir de um scalar Unicode.
pub fn native_str(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    // P491 — arg nomeado `base` (aplicável apenas a Int). Apenas `base` é aceite.
    let base_arg = args.named.get("base");
    if args.named.len() > 1 || (args.named.len() == 1 && base_arg.is_none()) {
        let bad = args
            .named
            .keys()
            .find(|k| k.as_str() != "base")
            .map(|k| k.as_str())
            .unwrap_or("?");
        return fail(
            MessageKey::UnexpectedNamedArgument,
            vec![MessageArg::Name(bad.into())],
        );
    }

    match args.items.as_slice() {
        [v] => {
            // P491: str(Int, base: n)
            if let Some(base_val) = base_arg {
                if let Value::Int(i) = v {
                    let base = match base_val {
                        Value::Int(b) => *b as u32,
                        other => return expected_found(&["integer"], other),
                    };
                    if !(2..=36).contains(&base) {
                        let diagnostic = SourceDiagnostic::error(
                            Span::detached(),
                            Message::new(
                                MessageKey::BaseOutOfRange,
                                vec![MessageArg::Int(2), MessageArg::Int(36)],
                            ),
                        );
                        return Err(vec![if base == 1 && *i > 0 {
                            diagnostic.with_hint(Message::new(
                                MessageKey::TryUnaryRepresentation,
                                vec![MessageArg::Int(*i)],
                            ))
                        } else {
                            diagnostic
                        }]);
                    }
                    return Ok(Value::Str(EcoString::from(format_radix(*i, base))));
                }
                return fail(MessageKey::BaseOnlyForIntegers, vec![]);
            }

            let s: String = match v {
                Value::None => "none".into(),
                Value::Bool(b) => if *b { "true" } else { "false" }.into(),
                Value::Int(i) => format_radix(*i, 10),
                Value::Float(f) => display_float(*f),
                Value::Str(s) => return Ok(Value::Str(s.clone())),
                Value::Symbol(symbol) => return Ok(Value::Str(symbol.value.clone())),
                Value::Label(label) => label.0.clone(),
                Value::Decimal(decimal) if decimal.0.is_sign_negative() => {
                    format!("\u{2212}{}", decimal.abs())
                }
                Value::Decimal(decimal) => decimal.to_string(),
                Value::Version(version) => version.to_string(),
                Value::Type(ty) => match ty.name() {
                    "int" => "integer",
                    "bool" => "boolean",
                    "str" => "string",
                    "relative" => "relative length",
                    name => name,
                }
                .into(),
                Value::Auto => "auto".into(),
                Value::Length(l) => format_length(l),
                Value::Ratio(r) => format!("{}%", r.to_percent()),
                Value::Angle(a) => format!("{}deg", a.to_deg()),
                Value::Bytes(b) => match std::str::from_utf8(b.as_slice()) {
                    Ok(s) => s.to_string(),
                    Err(_) => return fail(MessageKey::BytesNotValidUtf8, vec![]),
                },
                other => return expected_found(STR_TYPES, other),
            };
            Ok(Value::Str(EcoString::from(s)))
        }
        _ => arity_fail(args.items.len(), &["value"]),
    }
}

/// `str.from-unicode(codepoint)` → carácter correspondente ao scalar Unicode.
pub fn native_str_from_unicode(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    expect_no_named(&args.named)?;
    match args.items.as_slice() {
        [Value::Int(i)] => match u32::try_from(*i).ok().and_then(char::from_u32) {
            Some(c) => Ok(Value::Str(EcoString::from(c.to_string()))),
            _ if *i < 0 => fail(MessageKey::NumberMustBeAtLeastZero, vec![]),
            _ => fail(
                MessageKey::InvalidCodepoint,
                vec![MessageArg::Text(format!("{i:#x}"))],
            ),
        },
        [other] => expected_found(&["integer"], other),
        _ => arity_fail(args.items.len(), &["value"]),
    }
}

/// Converte um inteiro para a representação textual numa base 2–36.
/// P491: paridade vanilla `str(255, base: 16) == "ff"`.
pub(crate) fn format_radix(n: i64, base: u32) -> String {
    if n == 0 {
        return "0".to_string();
    }
    let negative = n < 0;
    let mut n = n.unsigned_abs();
    let mut result = String::new();
    while n > 0 {
        let digit = (n % u64::from(base)) as u32;
        let c = std::char::from_digit(digit, base).unwrap();
        result.push(c);
        n /= u64::from(base);
    }
    if negative {
        result.push('\u{2212}');
    }
    result.chars().rev().collect()
}

fn display_float(value: f64) -> String {
    if value.is_nan() {
        "NaN".into()
    } else if value.is_infinite() {
        format!("{}\u{221e}", if value < 0.0 { "\u{2212}" } else { "" })
    } else if value < 0.0 {
        format!("\u{2212}{}", value.abs())
    } else {
        format!("{}", value.abs())
    }
}

/// Formata Length como string (ex: "12pt", "1.5em", "6pt + 1em").
pub(crate) fn format_length(l: &Length) -> String {
    let abs = l.abs.to_pt();
    let em = l.em;
    match (abs == 0.0, em == 0.0) {
        (true, true) => "0pt".into(),
        (false, true) => format!("{abs}pt"),
        (true, false) => format!("{em}em"),
        (false, false) => format!("{abs}pt + {em}em"),
    }
}
#[cfg(test)]
mod tests_p699b_str_bytes {
    use super::*;
    use crate::entities::bytes::Bytes;
    use crate::entities::font_book::FontBook;
    use crate::entities::source::Source;
    use crate::entities::world_types::{Datetime, FileError, FileResult, Font, Library};
    use std::num::NonZeroU16;

    fn ctx() -> EvalContext {
        EvalContext::new()
    }

    fn test_file_id() -> FileId {
        FileId::from_raw(NonZeroU16::new(1).unwrap())
    }

    #[derive(Default)]
    struct NullWorld {
        library: Library,
        book: FontBook,
    }

    impl crate::contracts::world::World for NullWorld {
        fn library(&self) -> &Library {
            &self.library
        }
        fn book(&self) -> &FontBook {
            &self.book
        }
        fn main(&self) -> FileId {
            test_file_id()
        }
        fn source(&self, _: FileId) -> FileResult<Source> {
            Err(FileError::NotFound(Default::default()))
        }
        fn file(&self, _: FileId) -> FileResult<crate::entities::world_types::Bytes> {
            Err(FileError::NotFound(Default::default()))
        }
        fn font(&self, _: usize) -> Option<Font> {
            None
        }
        fn today(
            &self,
            _: Option<crate::entities::duration::Duration>,
        ) -> Option<Datetime> {
            None
        }
        fn read_bytes(
            &self,
            _current_file: FileId,
            path: &str,
        ) -> Result<std::sync::Arc<Vec<u8>>, crate::entities::source_result::Message>
        {
            Err(crate::entities::source_result::Message::external(format!(
                "ficheiro não encontrado: {}",
                path
            )))
        }
    }

    fn null_world() -> NullWorld {
        NullWorld::default()
    }

    /// P699b — `str()` sobre `Value::Bytes` válido UTF-8 decodifica (paridade
    /// vanilla `foundations/str.rs:871`). Reproduz o gap encontrado ao
    /// compilar `str(plugin("hello.wasm").hello())` via documento real.
    #[test]
    fn str_de_bytes_valido_utf8_decodifica() {
        let args = Args::positional(vec![Value::Bytes(Bytes::new(b"hello".to_vec()))]);
        let v = native_str(&mut ctx(), &args, &null_world(), test_file_id()).unwrap();
        assert_eq!(v, Value::Str("hello".into()));
    }

    #[test]
    fn str_de_bytes_invalido_utf8_erro_verbatim() {
        let args = Args::positional(vec![Value::Bytes(Bytes::new(vec![0xFF, 0xFE]))]);
        let e = native_str(&mut ctx(), &args, &null_world(), test_file_id()).unwrap_err();
        assert!(
            crate::compiler::stdlib::calc::described(&e[0]) == "BytesNotValidUtf8",
            "msg: {}",
            crate::compiler::stdlib::calc::described(&e[0]),
        );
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
    fn str_accepts_decimals_versions_and_types() {
        holds("str(decimal(\"3.140\")) == \"3.140\"");
        holds("str(version(1, 2)) == \"1.2\"");
        holds("str(int) == \"integer\"");
    }

    #[test]
    fn script_evaluation_str_uses_minus_sign() {
        holds(r#"str(-1) == "\u{2212}1""#);
        holds(r#"str(-123, base: 16) == "\u{2212}7b""#);
        holds(
            r#"str(12.0) == "12" and str(-3.14) == "\u{2212}3.14" and str(-0.0) == "0""#,
        );
        holds(r#"str(-9223372036854775807 - 1, base: 2).len() == 67"#);
    }
}

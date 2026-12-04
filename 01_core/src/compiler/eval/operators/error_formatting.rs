//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/eval/operators/error_formatting.md
//! @prompt-hash 05e4c4a6
//! @layer L1
//! @updated 2026-08-12
//!
//!
//! Mensagens de fronteira do dispatcher de operadores — formatos verbatim
//! do vanilla com os nomes longos de tipo (a mensagem é o observável).

use crate::entities::ast::expr::{BinOp, UnOp};
use crate::entities::source_result::{Message, MessageArg, MessageKey};
use crate::entities::value::Value;

/// **P842 (#39)** — mensagem de fronteira binária como chave da linguagem
/// (`ops::add/sub/mul/div`, `foundations/ops.rs:170,214,284,340`).
/// `Sub` inverte a ordem dos operandos ("cannot subtract {rhs} from {lhs}").
pub(crate) fn binary_mismatch(op: BinOp, lhs: &Value, rhs: &Value) -> Message {
    let a = MessageArg::Type(vanilla_type_name(lhs).to_string());
    let b = MessageArg::Type(vanilla_type_name(rhs).to_string());
    match op {
        BinOp::Add => Message::new(MessageKey::CannotAdd, vec![a, b]),
        BinOp::Sub => Message::new(MessageKey::CannotSubtract, vec![b, a]),
        BinOp::Mul => Message::new(MessageKey::CannotMultiply, vec![a, b]),
        BinOp::Div => Message::new(MessageKey::CannotDivide, vec![a, b]),
        BinOp::And
        | BinOp::Or
        | BinOp::Eq
        | BinOp::Neq
        | BinOp::Lt
        | BinOp::Leq
        | BinOp::Gt
        | BinOp::Geq
        | BinOp::Assign
        | BinOp::In
        | BinOp::NotIn
        | BinOp::AddAssign
        | BinOp::SubAssign
        | BinOp::MulAssign
        | BinOp::DivAssign => Message::new(
            MessageKey::CannotApplyBinary,
            vec![MessageArg::Text(op.as_str().to_string()), a, b],
        ),
    }
}

pub(crate) fn unary_mismatch(op: UnOp, operand: &Value) -> Message {
    let kind = MessageArg::Type(vanilla_type_name(operand).to_string());
    let generic = |kind: MessageArg| {
        Message::new(
            MessageKey::CannotApplyUnary,
            vec![MessageArg::Text(op.as_str().to_string()), kind],
        )
    };
    match op {
        UnOp::Pos => match operand {
            Value::Symbol(_)
            | Value::Str(_)
            | Value::Bytes(_)
            | Value::Content(_)
            | Value::LocatedContent(_, _)
            | Value::Array(_)
            | Value::Dict(_)
            | Value::Datetime(_) => {
                Message::new(MessageKey::CannotApplyUnaryPlus, vec![kind])
            }
            _other => generic(kind),
        },
        UnOp::Neg => match operand {
            Value::Datetime(_) => {
                Message::new(MessageKey::CannotApplyUnaryMinus, vec![kind])
            }
            _other => generic(kind),
        },
        UnOp::Not => generic(kind),
    }
}

/// **P842 (#39)** — nome longo do tipo como nas mensagens do vanilla
/// (`long_name` de cada `#[ty]`: `integer`, `boolean`, `string`,
/// `relative length`, …). Distinto de `Value::type_name()` (nomes curtos
/// do `type()`/`repr`).
pub(crate) fn vanilla_type_name(v: &Value) -> &'static str {
    match v {
        Value::None => "none",
        Value::Auto => "auto",
        Value::Bool(_) => "boolean",
        Value::Int(_) => "integer",
        Value::Float(_) => "float",
        Value::Str(_) => "string",
        Value::Array(_) => "array",
        Value::Dict(_) => "dictionary",
        Value::Module(_) => "module",
        Value::Datetime(_) => "datetime",
        Value::Func(_) => "function",
        Value::Content(_) | Value::LocatedContent(_, _) => "content",
        Value::Length(_) => "length",
        Value::Relative(_) => "relative length",
        Value::Ratio(_) => "ratio",
        Value::Angle(_) => "angle",
        Value::Color(_) => "color",
        Value::Stroke(_) => "stroke",
        Value::Fraction(_) => "fraction",
        Value::Align(_) => "alignment",
        Value::Location(_) => "location",
        Value::Gradient(_) => "gradient",
        Value::Regex(_) => "regex",
        Value::Tiling(_) => "tiling",
        Value::Bytes(_) => "bytes",
        Value::Decimal(_) => "decimal",
        Value::Duration(_) => "duration",
        Value::Version(_) => "version",
        Value::Selector(_) => "selector",
        Value::Symbol(_) => "symbol",
        Value::Args(_) => "arguments",
        Value::State(_) => "state",
        Value::Counter(_) => "counter",
        Value::Label(_) => "label",
        Value::Dir(_) => "direction",
        Value::Path(_) => "path",
        Value::Type(_) => "type",
        // **P1473** — `color.spot(...)`: mensagens de cast medidas usam
        // "spot colorant" (ex.: "expected color, found spot colorant").
        Value::SpotColorant(_) => "spot colorant",
    }
}

// ── Testes ─────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::super::eval_binary_op;
    use super::*;

    /// **P842 (achado #39 de P831)** — fronteira genérica com os formatos
    /// verbatim do vanilla (`foundations/ops.rs:170,214,284,340,500`) e os
    /// nomes longos de tipo (`integer`, `direction`, `relative length`, …).
    /// Medido nos dois binários (`temp/p842/l8_probe_*.typ`).
    #[test]
    fn p842_l8_fronteira_mensagens_vanilla() {
        let dir = || Value::Dir(crate::entities::dir::Dir::LTR);
        // O caso do achado: `2 * ltr`.
        assert_eq!(
            eval_binary_op(BinOp::Mul, Value::Int(2), dir()).unwrap_err(),
            "CannotMultiply(integer, direction)"
        );
        // Ordem invertida preservada: `ltr * 2`.
        assert_eq!(
            eval_binary_op(BinOp::Mul, dir(), Value::Int(2)).unwrap_err(),
            "CannotMultiply(direction, integer)"
        );
        // Add: "cannot add {a} and {b}".
        assert_eq!(
            eval_binary_op(
                BinOp::Add,
                Value::Length(crate::entities::layout_types::Length::em(1.0)),
                dir()
            )
            .unwrap_err(),
            "CannotAdd(length, direction)"
        );
        // Sub: "cannot subtract {b} from {a}" (ordem invertida no vanilla).
        assert_eq!(
            eval_binary_op(
                BinOp::Sub,
                Value::Length(crate::entities::layout_types::Length::pt(1.0)),
                dir()
            )
            .unwrap_err(),
            "CannotSubtract(direction, length)"
        );
        // Div: "cannot divide {a} by {b}".
        assert_eq!(
            eval_binary_op(BinOp::Div, Value::Int(1), dir()).unwrap_err(),
            "CannotDivide(integer, direction)"
        );
        // Comparação: "cannot compare {a} and {b}".
        assert_eq!(
            eval_binary_op(BinOp::Lt, dir(), Value::Int(2)).unwrap_err(),
            "CannotCompare(direction, integer)"
        );
        // Nomes longos: bool→boolean, str→string, relative→relative length.
        assert_eq!(
            eval_binary_op(BinOp::Add, Value::Bool(true), Value::Int(1)).unwrap_err(),
            "CannotAdd(boolean, integer)"
        );
        assert_eq!(
            eval_binary_op(
                BinOp::Add,
                Value::Relative(
                    crate::entities::rel::Rel::from_percent(50.0)
                        + crate::entities::layout_types::Length::pt(1.0)
                ),
                dir()
            )
            .unwrap_err(),
            "CannotAdd(relative length, direction)"
        );

        // P1216 — spelling da linguagem, nunca o nome Debug da enum Rust.
        assert_eq!(
            eval_binary_op(BinOp::In, Value::Int(1), Value::Str("hello".into()))
                .unwrap_err(),
            "CannotApplyBinary(in, integer, string)"
        );
        assert_eq!(
            eval_binary_op(BinOp::NotIn, Value::Int(1), Value::Str("hello".into()))
                .unwrap_err(),
            "CannotApplyBinary(not in, integer, string)"
        );
    }
}

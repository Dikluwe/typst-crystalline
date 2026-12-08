//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/lexer/code.md
//! @prompt-hash 021836b8
//! @layer L1
//! @updated 2026-04-23
//!
//! Lexer do Typst — modo `Code`. Extraído de `lexer/mod.rs` no
//! Passo 96.9 conforme ADR-0037.

use std::num::IntErrorKind;

use crate::entities::source_result::{Message, MessageArg, MessageKey};
use crate::entities::syntax_kind::SyntaxKind;
use crate::entities::syntax_node::SyntaxErrorKind;

use super::{is_id_continue, is_id_start, keyword, Lexer};

/// Code.
impl Lexer<'_> {
    pub(super) fn code(&mut self, start: usize, c: char) -> SyntaxKind {
        match c {
            '<' if self.s.at(is_id_continue) => self.label(),
            '0'..='9' => self.number(start, c),
            '.' if self.s.at(char::is_ascii_digit) => self.number(start, c),
            '"' => self.string(),

            '=' if self.s.eat_if('=') => SyntaxKind::EqEq,
            '!' if self.s.eat_if('=') => SyntaxKind::ExclEq,
            '<' if self.s.eat_if('=') => SyntaxKind::LtEq,
            '>' if self.s.eat_if('=') => SyntaxKind::GtEq,
            '+' if self.s.eat_if('=') => SyntaxKind::PlusEq,
            '-' | '\u{2212}' if self.s.eat_if('=') => SyntaxKind::HyphEq,
            '*' if self.s.eat_if('=') => SyntaxKind::StarEq,
            '/' if self.s.eat_if('=') => SyntaxKind::SlashEq,
            '.' if self.s.eat_if('.') => SyntaxKind::Dots,
            '=' if self.s.eat_if('>') => SyntaxKind::Arrow,

            '{' => SyntaxKind::LeftBrace,
            '}' => SyntaxKind::RightBrace,
            '[' => SyntaxKind::LeftBracket,
            ']' => SyntaxKind::RightBracket,
            '(' => SyntaxKind::LeftParen,
            ')' => SyntaxKind::RightParen,
            '$' => SyntaxKind::Dollar,
            ',' => SyntaxKind::Comma,
            ';' => SyntaxKind::Semicolon,
            ':' => SyntaxKind::Colon,
            '.' => SyntaxKind::Dot,
            '+' => SyntaxKind::Plus,
            '-' | '\u{2212}' => SyntaxKind::Minus,
            '*' => SyntaxKind::Star,
            '/' => SyntaxKind::Slash,
            '=' => SyntaxKind::Eq,
            '<' => SyntaxKind::Lt,
            '>' => SyntaxKind::Gt,

            c if is_id_start(c) => self.ident(start),

            c => self.invalid_char_in_code(c),
        }
    }

    /// Error for an invalid character in code, but try to give good hints for
    /// commonly confusing operators.
    fn invalid_char_in_code(&mut self, c: char) -> SyntaxKind {
        let invalid_char = || {
            Message::new(
                MessageKey::CharNotValidInCode,
                vec![MessageArg::Text(c.to_string())],
            )
        };
        let invalid_str = |s: &str| {
            Message::new(
                MessageKey::StrNotValidInCode,
                vec![MessageArg::Text(s.to_string())],
            )
        };
        match c {
            // Give a custom hint if we immediately follow a hash.
            _ if self.s.scout(-2) == Some('#') => {
                self.error(invalid_char());
                // This is only an accurate hint if we just came from markup or
                // math, but `#!` or `##` in code should be rare enough that
                // it's fine (and the first hash will produce its own error).
                self.hint(Message::plain(MessageKey::PrecedingHashCodeMode));
                self.hint(Message::plain(MessageKey::TryEscapingHash));
                // The span for these hints isn't great, but it's hard to fix.
            }
            '#' => {
                self.error(invalid_char());
                self.hint(Message::plain(MessageKey::AlreadyInCodeMode));
                self.hint(Message::plain(MessageKey::TryRemovingHash));
            }
            '&' if self.s.eat_if('&') => {
                self.error(invalid_str("&&"));
                self.hint(Message::plain(MessageKey::AndForLogicalAnd));
            }
            '|' if self.s.eat_if('|') => {
                self.error(invalid_str("||"));
                self.hint(Message::plain(MessageKey::OrForLogicalOr));
            }
            '!' => {
                self.error(invalid_char());
                self.hint(Message::plain(MessageKey::NotForNegation));
                self.hint(Message::plain(MessageKey::MeantNotEqual));
            }
            '~' if self.s.eat_if('=') => {
                self.error(invalid_str("~="));
                self.hint(Message::plain(MessageKey::NotEqualOperator));
            }
            _ => {
                self.error(invalid_char());
            }
        }
        SyntaxKind::Error
    }

    fn ident(&mut self, start: usize) -> SyntaxKind {
        self.s.eat_while(is_id_continue);
        let ident = self.s.from(start);

        let prev = self.s.get(0..start);
        if !prev.ends_with(['.', '@']) || prev.ends_with("..") {
            if let Some(keyword) = keyword(ident) {
                return keyword;
            }
        }

        if ident == "_" {
            SyntaxKind::Underscore
        } else {
            SyntaxKind::Ident
        }
    }

    fn number(&mut self, start: usize, first_c: char) -> SyntaxKind {
        // Handle alternative integer bases.
        let base = match first_c {
            '0' if self.s.eat_if('b') => 2,
            '0' if self.s.eat_if('o') => 8,
            '0' if self.s.eat_if('x') => 16,
            _ => 10,
        };

        // Read the initial digits.
        if base == 16 {
            self.s.eat_while(char::is_ascii_alphanumeric);
        } else {
            self.s.eat_while(char::is_ascii_digit);
        }

        // Read floating point digits and exponents.
        let mut is_float = false;
        if base == 10 {
            // Read digits following a dot. Make sure not to confuse a spread
            // operator or a method call for the decimal separator.
            if first_c == '.' {
                is_float = true; // We already ate the trailing digits above.
            } else if !self.s.at("..")
                && !self.s.scout(1).is_some_and(is_id_start)
                && self.s.eat_if('.')
            {
                is_float = true;
                self.s.eat_while(char::is_ascii_digit);
            }

            // Read the exponent.
            if !self.s.at("em") && self.s.eat_if(['e', 'E']) {
                is_float = true;
                self.s.eat_if(['+', '-']);
                self.s.eat_while(char::is_ascii_digit);
            }
        }

        let number = self.s.from(start);
        let suffix = self.s.eat_while(|c: char| c.is_ascii_alphanumeric() || c == '%');

        let mut suffix_result = match suffix {
            "" => Ok(None),
            "pt" | "mm" | "cm" | "in" | "deg" | "rad" | "em" | "fr" | "%" => Ok(Some(())),
            _ => Err(Message::new(
                MessageKey::InvalidNumberSuffix,
                vec![MessageArg::Text(suffix.to_string())],
            )),
        };

        let number_result = if is_float && number.parse::<f64>().is_err() {
            // The only invalid case should be when a float lacks digits after
            // the exponent: e.g. `1.2e`, `2.3E-`, or `1EM`.
            Err(Message::new(
                MessageKey::InvalidFloatingPointNumber,
                vec![MessageArg::Text(number.to_string())],
            ))
        } else if base == 10 {
            Ok(())
        } else {
            let name = match base {
                2 => "binary",
                8 => "octal",
                16 => "hexadecimal",
                _ => unreachable!(),
            };
            // The index `[2..]` skips the leading `0b`/`0o`/`0x`.
            match i64::from_str_radix(&number[2..], base) {
                Ok(_) if suffix.is_empty() => Ok(()),
                Ok(value) => {
                    if suffix_result.is_ok() {
                        suffix_result = Err(Message::new(
                            MessageKey::TryUsingDecimalNumber,
                            vec![MessageArg::Text(format!("{value}{suffix}"))],
                        ));
                    }
                    Err(Message::new(
                        MessageKey::NumberCannotHaveSuffix,
                        vec![MessageArg::Type(name.to_string())],
                    ))
                }
                Err(e) if *e.kind() == IntErrorKind::Empty => {
                    Err(Message::plain(match base {
                        2 => MessageKey::ExpectedBinaryNumber,
                        8 => MessageKey::ExpectedOctalNumber,
                        _ => MessageKey::ExpectedHexadecimalNumber,
                    }))
                }
                Err(_) if suffix_result.is_err() => Err(Message::new(
                    MessageKey::InvalidBaseNumber,
                    vec![
                        MessageArg::Type(name.to_string()),
                        MessageArg::Text(number.to_string()),
                    ],
                )),
                Err(_) => Ok(()),
            }
        };

        // Return our number or write an error with helpful hints.
        let hex_error_kind = if base == 16 {
            SyntaxErrorKind::InvalidHexNumber
        } else {
            SyntaxErrorKind::Other
        };

        match (number_result, suffix_result) {
            // Valid numbers :D
            (Ok(()), Ok(None)) if is_float => SyntaxKind::Float,
            (Ok(()), Ok(None)) => SyntaxKind::Int,
            (Ok(()), Ok(Some(()))) => SyntaxKind::Numeric,
            // Invalid numbers :(
            (Err(number_err), Err(suffix_err)) => {
                let error = self.error_with_kind(number_err, hex_error_kind);
                self.hint(suffix_err);
                error
            }
            (Ok(()), Err(msg)) | (Err(msg), Ok(_)) => {
                self.error_with_kind(msg, hex_error_kind)
            }
        }
    }

    pub(super) fn string(&mut self) -> SyntaxKind {
        let mut escaped = false;
        self.s.eat_until(|c| {
            let stop = c == '"' && !escaped;
            escaped = c == '\\' && !escaped;
            stop
        });

        if !self.s.eat_if('"') {
            return self.error(Message::plain(MessageKey::UnclosedString));
        }

        SyntaxKind::Str
    }
}

#[cfg(test)]
mod smoke {
    #[test]
    fn module_compila_e_carrega() {}
}

#[cfg(test)]
mod int_literal_parity_tests {
    use crate::compiler::lexer::Lexer;
    use crate::entities::source_result::MessageKey;
    use crate::entities::syntax_kind::SyntaxKind;
    use crate::entities::syntax_mode::SyntaxMode;

    fn first(text: &str) -> (SyntaxKind, Vec<MessageKey>) {
        let mut lexer = Lexer::new(text, SyntaxMode::Code);
        let (kind, node) = lexer.next();
        let keys = node
            .errors()
            .into_iter()
            .flat_map(|e| {
                let mut keys = vec![e.message.key];
                keys.extend(e.hints.iter().map(|h| h.key));
                keys
            })
            .collect();
        (kind, keys)
    }

    #[test]
    fn out_of_range_and_invalid_digit_literals_lex_as_int() {
        for text in
            ["9223372036854775808", "18446744073709551615", "0b123", "0o789", "0x123z4"]
        {
            assert_eq!(first(text), (SyntaxKind::Int, vec![]), "{text}");
        }
        assert_eq!(first("9223372036854775808.").0, SyntaxKind::Float);
    }

    #[test]
    fn empty_base_literal_expects_digits() {
        assert_eq!(
            first("0x"),
            (SyntaxKind::Error, vec![MessageKey::ExpectedHexadecimalNumber])
        );
        assert_eq!(
            first("0o"),
            (SyntaxKind::Error, vec![MessageKey::ExpectedOctalNumber])
        );
        assert_eq!(
            first("0b"),
            (SyntaxKind::Error, vec![MessageKey::ExpectedBinaryNumber])
        );
    }

    #[test]
    fn invalid_base_literal_with_bad_suffix_keeps_number_error() {
        assert_eq!(
            first("0b12u"),
            (
                SyntaxKind::Error,
                vec![MessageKey::InvalidBaseNumber, MessageKey::InvalidNumberSuffix]
            )
        );
    }
}

//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/entities/source_result.md
//! @prompt-hash 4f93f13c
//! @layer L1
//! @updated 2026-10-05

use crate::entities::span::{Span, Spanned};

/// Severidade de um diagnóstico do compilador.
#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub enum Severity {
    /// Erro fatal.
    Error,
    /// Aviso não-fatal.
    Warning,
}

/// Ponto de rastreio para stack traces de erros de compilação.
///
/// Variantes baseadas em `typst-library/src/diag.rs` — EcoString → String (ADR-0015).
#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub enum Tracepoint {
    /// Uma chamada de função com nome opcional.
    Call(Option<String>),
    /// Aplicação de uma show rule.
    Show(String),
    /// Import de um módulo.
    Import(String),
    /// Include de um módulo.
    Include(String),
}

macro_rules! message_keys {
    ($($(#[$doc:meta])* $key:ident),* $(,)?) => {
        /// The identity of one diagnostic message of the language (ADR-0133).
        ///
        /// A closed set: L2 owns the text of each key, per locale.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum MessageKey {
            $($(#[$doc])* $key,)*
        }

        impl MessageKey {
            /// Every key, in declaration order.
            pub const ALL: &'static [MessageKey] = &[$(MessageKey::$key,)*];

            /// The variant's name, which is the catalog's key.
            pub fn name(self) -> &'static str {
                match self {
                    $(MessageKey::$key => stringify!($key),)*
                }
            }
        }
    };
}

message_keys! {
    /// `missing argument: {0}`.
    MissingArgument,
    /// `unexpected argument`.
    UnexpectedArgument,
    /// `unexpected argument: {0}`.
    UnexpectedNamedArgument,
    /// ``the argument `{0}` is positional``.
    PositionalNamed,
    /// Hint: ``try removing `{0}:` ``.
    TryRemovingName,
    /// `expected {0}, found {1}`.
    ExpectedFound,
    /// `integer value is too large`.
    IntegerTooLarge,
    /// `integer value is too small`.
    IntegerTooSmall,
    /// Hint: `value does not fit into a signed 64-bit integer`.
    ValueDoesNotFitI64,
    /// Hint: `try using a floating point number`.
    TryUsingFloat,
    /// `string must not be empty`.
    StringMustNotBeEmpty,
    /// `string contains invalid digits`.
    StringInvalidDigits,
    /// `string contains invalid digits for a base {0} integer`.
    StringInvalidDigitsBase,
    /// `base is only supported for strings`.
    BaseOnlyForStrings,
    /// `base must be between {0} and {1}`.
    BaseOutOfRange,
    /// `number too large`.
    NumberTooLarge,
    /// `invalid float: {0}`.
    InvalidFloat,
    /// `number must not be zero`.
    NumberMustNotBeZero,
}

/// A typed argument of a [`Message`] (ADR-0133).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum MessageArg {
    /// An identifier such as a parameter or field name.
    Name(String),
    /// A language type name such as `integer`.
    Type(String),
    /// A list of accepted types or quoted literals, rendered as a language list.
    Types(Vec<String>),
    /// A value's repr.
    Repr(String),
    /// A number.
    Int(i64),
    /// Source text quoted verbatim.
    Text(String),
    /// Text from outside the compiler, shown verbatim and never translated.
    External(String),
}

/// A diagnostic message as a key and its arguments; L2 renders the text.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Message {
    /// Which message.
    pub key: MessageKey,
    /// The arguments, by position.
    pub args: Vec<MessageArg>,
}

impl Message {
    /// A message of `key` with `args`.
    pub fn new(key: MessageKey, args: Vec<MessageArg>) -> Self {
        Self { key, args }
    }
}

/// Diagnóstico emitido pelo compilador Typst.
///
/// Migrado de `typst-library/src/diag.rs`. Substituições aplicadas:
/// - `EcoString` → `String` (ADR-0015)
/// - `EcoVec` → `Vec` (ADR-0015)
/// - Hints simplificados para `Vec<String>` sem Spanned (span adicionado quando eval() migrar)
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SourceDiagnostic {
    /// Severidade do diagnóstico.
    pub severity: Severity,
    /// Span do nó relevante no código fonte.
    pub span: Span,
    /// Mensagem descritiva do problema.
    pub message: String,
    /// Hints adicionais para o utilizador.
    pub hints: Vec<String>,
    /// The keyed message (ADR-0133); when set, `message` is empty.
    pub keyed: Option<Message>,
    /// Keyed hints (ADR-0133), shown after the legacy `hints`.
    pub keyed_hints: Vec<Message>,
    /// Stack trace de chamadas que levaram ao problema.
    pub trace: Vec<Spanned<Tracepoint>>,
}

impl SourceDiagnostic {
    /// Cria um novo erro.
    pub fn error(span: Span, message: impl Into<String>) -> Self {
        Self {
            severity: Severity::Error,
            span,
            message: message.into(),
            hints: vec![],
            keyed: None,
            keyed_hints: vec![],
            trace: vec![],
        }
    }

    /// Cria um novo aviso.
    pub fn warning(span: Span, message: impl Into<String>) -> Self {
        Self {
            severity: Severity::Warning,
            span,
            message: message.into(),
            hints: vec![],
            keyed: None,
            keyed_hints: vec![],
            trace: vec![],
        }
    }

    /// A keyed error (ADR-0133): `message` stays empty.
    pub fn error_key(span: Span, message: Message) -> Self {
        Self { keyed: Some(message), ..Self::error(span, String::new()) }
    }

    /// A keyed warning (ADR-0133): `message` stays empty.
    pub fn warning_key(span: Span, message: Message) -> Self {
        Self { keyed: Some(message), ..Self::warning(span, String::new()) }
    }

    /// Adds a keyed hint (ADR-0133).
    pub fn with_hint_key(mut self, hint: Message) -> Self {
        self.keyed_hints.push(hint);
        self
    }

    /// Adiciona um hint ao diagnóstico (builder pattern).
    pub fn with_hint(mut self, hint: impl Into<String>) -> Self {
        self.hints.push(hint.into());
        self
    }
}

/// Resultado de uma operação do compilador Typst.
///
/// `EcoVec<SourceDiagnostic>` substituído por `Vec<SourceDiagnostic>` (ADR-0015).
pub type SourceResult<T> = Result<T, Vec<SourceDiagnostic>>;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entities::span::Span;

    #[test]
    fn error_construtor() {
        let d = SourceDiagnostic::error(Span::detached(), "msg");
        assert_eq!(d.severity, Severity::Error);
        assert_eq!(d.message, "msg");
        assert!(d.hints.is_empty());
        assert!(d.trace.is_empty());
    }

    #[test]
    fn warning_construtor() {
        let d = SourceDiagnostic::warning(Span::detached(), "warn");
        assert_eq!(d.severity, Severity::Warning);
        assert_eq!(d.message, "warn");
    }

    #[test]
    fn keyed_constructors() {
        let m = Message::new(MessageKey::MissingArgument, vec![MessageArg::Name("value".into())]);
        let d = SourceDiagnostic::error_key(Span::detached(), m.clone())
            .with_hint_key(Message::new(MessageKey::TryUsingFloat, vec![]));
        assert_eq!(d.severity, Severity::Error);
        assert!(d.message.is_empty() && d.hints.is_empty());
        assert_eq!(d.keyed, Some(m.clone()));
        assert_eq!(d.keyed_hints.len(), 1);
        let w = SourceDiagnostic::warning_key(Span::detached(), m);
        assert_eq!(w.severity, Severity::Warning);
    }

    #[test]
    fn message_key_names_match_all() {
        assert_eq!(MessageKey::MissingArgument.name(), "MissingArgument");
        let mut names: Vec<_> = MessageKey::ALL.iter().map(|k| k.name()).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), MessageKey::ALL.len());
    }

    #[test]
    fn with_hint() {
        let d = SourceDiagnostic::error(Span::detached(), "e").with_hint("try this");
        assert_eq!(d.hints, vec!["try this"]);
    }

    #[test]
    fn with_multiple_hints() {
        let d = SourceDiagnostic::error(Span::detached(), "e")
            .with_hint("hint 1")
            .with_hint("hint 2");
        assert_eq!(d.hints.len(), 2);
        assert_eq!(d.hints[0], "hint 1");
        assert_eq!(d.hints[1], "hint 2");
    }

    #[test]
    fn source_result_ok() {
        // Usa função para evitar clippy::unnecessary_literal_unwrap
        fn make_ok() -> SourceResult<u32> {
            Ok(42)
        }
        let r = make_ok();
        assert!(r.is_ok());
        assert_eq!(r.unwrap(), 42);
    }

    #[test]
    fn source_result_err() {
        // Usa função para evitar clippy::unnecessary_literal_unwrap
        fn make_err() -> SourceResult<u32> {
            Err(vec![SourceDiagnostic::error(Span::detached(), "e")])
        }
        let r = make_err();
        assert!(r.is_err());
        let diags = r.unwrap_err();
        assert_eq!(diags.len(), 1);
    }

    #[test]
    fn tracepoint_variants_exist() {
        // Contrato correcto — todas as variantes reais de Tracepoint existem
        let _ = Tracepoint::Call(None);
        let _ = Tracepoint::Call(Some("foo".into()));
        let _ = Tracepoint::Show("bar".into());
        let _ = Tracepoint::Import("mod".into());
        let _ = Tracepoint::Include("file".into());
    }
}

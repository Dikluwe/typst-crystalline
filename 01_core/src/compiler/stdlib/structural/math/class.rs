//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/structural/math/class.md
//! @prompt-hash 4c6e9874
//! @layer L1
//! @updated 2026-09-30
//!
//! Cast e construção semântica de `math.class`.

use crate::compiler::eval::EvalContext;
use crate::entities::args::Args;
use crate::entities::content::Content;
use crate::entities::file_id::FileId;
use crate::entities::source_result::SourceResult;
use crate::compiler::stdlib::{expected_diag, found_diag, missing_arg_diag, unexpected_named_diag};
use crate::entities::span::Span;
use crate::entities::value::Value;

// P772y — `math.class` força a classe do body para o espaçamento automático;
// o body mantém o layout normal. Esta unidade só constrói o carrier.

/// `class(class, body)` — emite `Content::MathClassOverride { class, body }`.
/// `class` é obrigatório e pertence ao domínio público de onze nomes do
/// oracle atual; `alphabetic`, `glyph-part`, `space` e `special` continuam
/// internos. `body` passa pelo conversor de conteúdo existente.
pub fn native_math_class(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    // **P825** — domínio do cast do vanilla + mensagem verbatim.
    const CAST_DOMAIN: [&str; 11] = [
        "normal",
        "punctuation",
        "opening",
        "closing",
        "fence",
        "large",
        "relation",
        "unary",
        "binary",
        "vary",
        "diacritic",
    ];
    const CAST_ACCEPTED: [&str; 11] = [
        "\"normal\"",
        "\"punctuation\"",
        "\"opening\"",
        "\"closing\"",
        "\"fence\"",
        "\"large\"",
        "\"relation\"",
        "\"unary\"",
        "\"binary\"",
        "\"vary\"",
        "\"diacritic\"",
    ];

    let class_name = match args.items.first() {
        Some(Value::Str(s)) => s.clone(),
        Some(other) => {
            return Err(vec![found_diag(Span::detached(), &CAST_ACCEPTED, other)])
        }
        None => {
            return Err(vec![missing_arg_diag(Span::detached(), "class")])
        }
    };
    if !CAST_DOMAIN.contains(&class_name.as_str()) {
        return Err(vec![expected_diag(Span::detached(), &CAST_ACCEPTED)]);
    }
    // Domínio verificado acima — `parse_math_class` reconhece necessariamente.
    let class = crate::entities::math_class::parse_math_class(class_name.as_str())
        .expect("domínio do cast vanilla é subset dos 15 nomes reconhecidos");

    let body = match args.items.get(1) {
        Some(body) => super::casts::math_lr_content_value(body, Span::detached())?,
        None => {
            return Err(vec![missing_arg_diag(Span::detached(), "body")])
        }
    };

    if let Some(k) = args.named.keys().next() {
        return Err(vec![unexpected_named_diag(Span::detached(), k)]);
    }

    Ok(Value::Content(Content::math_class_override(class, body)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contracts::world::World;
    use crate::entities::content::Content;
    use crate::entities::font_book::FontBook;
    use crate::entities::source::Source;
    use crate::entities::world_types::{
        Bytes, Datetime, FileError, FileResult, Font, Library,
    };
    use std::num::NonZeroU16;

    #[derive(Default)]
    pub(super) struct NullWorld {
        library: Library,
        book: FontBook,
    }
    impl World for NullWorld {
        fn library(&self) -> &Library {
            &self.library
        }
        fn book(&self) -> &FontBook {
            &self.book
        }
        fn main(&self) -> FileId {
            FileId::from_raw(NonZeroU16::new(1).unwrap())
        }
        fn source(&self, _: FileId) -> FileResult<Source> {
            Err(FileError::NotFound(Default::default()))
        }
        fn file(&self, _: FileId) -> FileResult<Bytes> {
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
    }

    #[test]
    fn internal_class_name_is_rejected_by_public_cast() {
        let args = Args::positional(vec![
            Value::Str("alphabetic".into()),
            Value::Content(Content::text("x")),
        ]);
        let file = FileId::from_raw(NonZeroU16::new(1).unwrap());
        let error = native_math_class(
            &mut EvalContext::new(),
            &args,
            &NullWorld::default(),
            file,
        )
        .unwrap_err();
        assert_eq!(
            crate::entities::source_result::described(&error[0]),
            r#"Expected("normal"|"punctuation"|"opening"|"closing"|"fence"|"large"|"relation"|"unary"|"binary"|"vary"|"diacritic")"#
        );
    }
}

#[cfg(test)]
mod readiness_math_tests {
    use super::tests::NullWorld;
    use super::*;
    use crate::entities::math_class::MathClass;
    use std::num::NonZeroU16;

    #[test]
    fn readiness_math_class_accepts_diacritic() {
        let args = Args::positional(vec![
            Value::Str("diacritic".into()),
            Value::Content(Content::Symbol("x".into())),
        ]);
        let result = native_math_class(
            &mut EvalContext::new(),
            &args,
            &NullWorld::default(),
            FileId::from_raw(NonZeroU16::new(1).unwrap()),
        )
        .expect("current public class");
        let Value::Content(Content::MathClassOverride(e)) = result else {
            panic!("class carrier lost")
        };
        assert_eq!(e.class, MathClass::Diacritic);
        assert!(matches!(&e.body,Content::Symbol(text) if text=="x"));
    }
}

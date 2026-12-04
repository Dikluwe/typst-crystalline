//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/structural/title.md
//! @prompt-hash ba8f20fc
//! @layer L1
//! @updated 2026-08-13
//!
//! `title` — título do documento (lê `document_info`).
//!
//! Separado de `structural/sectioning.rs` em 2026-08-13: a fronteira anterior
//! estava sustentada por um cluster de co-mudança que não existia (artefacto
//! de atribuição da ferramenta). Fronteira nova medida no L0 deste nó.

use crate::compiler::eval::EvalContext;
use crate::compiler::stdlib::{found_diag, key_diag, unexpected_named_diag};
use crate::entities::args::Args;
use crate::entities::content::Content;
use crate::entities::file_id::FileId;
use crate::entities::source_result::{Message, MessageKey, SourceResult};
use crate::entities::span::Span;
use crate::entities::value::Value;

/// `title(body?)` — emite `Content::Title`.
///
/// **P765a**: paridade com vanilla CLI 0.15.0. Aceita body posicional
/// (content ou string) ou named `body`. Se omitido, usa o metadado
/// `document.title` definido por `#set document(title: ...)`. Se este
/// também estiver ausente, produz erro.
pub fn native_title(
    ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    // Named `body` tem prioridade sobre posicional (paridade vanilla).
    let body_named = args.named.get("body").and_then(|v| match v {
        Value::Content(c) => Some(Ok(c.clone())),
        Value::Str(s) => Some(Ok(Content::text(s.as_str()))),
        Value::None | Value::Auto => None,
        other => Some(Err(vec![found_diag(Span::detached(), &["content"], other)])),
    });

    let body_positional = if args.items.is_empty() {
        None
    } else {
        match args.items.first() {
            Some(Value::Content(c)) => Some(Ok(c.clone())),
            Some(Value::Str(s)) => Some(Ok(Content::text(s.as_str()))),
            Some(Value::Auto) => None,
            Some(other) => {
                Some(Err(vec![found_diag(Span::detached(), &["content"], other)]))
            }
            None => None,
        }
    };

    let body = match (body_named, body_positional) {
        (Some(Ok(_)), Some(Ok(_))) => {
            return Err(vec![unexpected_named_diag(Span::detached(), "body")])
        }
        (Some(Ok(b)), _) => b,
        (Some(Err(e)), _) => return Err(e),
        (None, Some(Ok(b))) => b,
        (None, Some(Err(e))) => return Err(e),
        (None, None) => match &ctx.document_info.title {
            Some(t) => Content::text(t.as_str()),
            None => {
                return Err(vec![key_diag(
                    Span::detached(),
                    MessageKey::DocumentTitleNotSet,
                    vec![],
                )
                .with_hint(Message::new(MessageKey::TrySetDocumentTitle, vec![]))
                .with_hint(Message::new(MessageKey::TryTitleBody, vec![]))])
            }
        },
    };

    Ok(Value::Content(Content::Title(std::sync::Arc::new(
        crate::entities::elements::title::TitleElem::new(body),
    ))))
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

    #[test]
    fn title_auto_reads_the_document_title() {
        assert!(matches!(
            evaluate("[#set document(title: [T]); #title(auto)]"),
            Value::Content(_)
        ));
    }
}

//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/structural/markup.md
//! @prompt-hash eff862bf
//! @layer L1
//! @updated 2026-08-12
//!
//! Nativas de markup inline: `strong`, `emph`, `raw`, `link`.
//!
//! Extraído de `stdlib/structural.rs` no Passo 1014 conforme ADR-0109
//! (atomização — forma B, free function no arquivo da unidade).

use crate::entities::file_id::FileId;
use ecow::EcoString;

use crate::compiler::stdlib::expect_no_named;

use crate::compiler::eval::EvalContext;
use crate::compiler::stdlib::{
    found_diag, key_diag, missing_arg_diag, unexpected_named_diag,
};
use crate::entities::args::Args;
use crate::entities::content::Content;
use crate::entities::source_result::{MessageArg, MessageKey, SourceResult};
use crate::entities::span::Span;
use crate::entities::value::Value;

// ── Sentinelas e construtores de nós estruturais (Passo 69) ─────────────────

/// `strong(body)` — emite `Content::Styled([Bold(true)], body)`
/// (Passo 101) ou serve como selector em show rules.
pub fn native_strong(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    expect_no_named(&args.named)?;
    let body = match args.items.first() {
        Some(Value::Content(c)) => c.clone(),
        Some(Value::Str(s)) => Content::text(s.as_str()),
        Some(Value::None) => Content::Empty,
        Some(other) => {
            return Err(vec![found_diag(Span::detached(), &["content"], other)])
        }
        None => Content::Empty,
    };
    Ok(Value::Content(Content::strong(body)))
}

/// `emph(body)` — emite `Content::Styled([Italic(true)], body)`
/// (Passo 101) ou serve como selector em show rules.
pub fn native_emph(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    expect_no_named(&args.named)?;
    let body = match args.items.first() {
        Some(Value::Content(c)) => c.clone(),
        Some(Value::Str(s)) => Content::text(s.as_str()),
        Some(Value::None) => Content::Empty,
        Some(other) => {
            return Err(vec![found_diag(Span::detached(), &["content"], other)])
        }
        None => Content::Empty,
    };
    Ok(Value::Content(Content::emph(body)))
}

/// `raw(text, lang:?, block:?)` — cria `Content::Raw` ou serve como selector em show rules.
/// Aceita apenas string — não faz sentido semântico aceitar Content aqui.
/// P502: `lang` e `block` named opcionais; syntax highlighting real continua scope-out.
pub fn native_raw(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    let text: EcoString = match args.items.first() {
        Some(Value::Str(s)) => s.clone(),
        Some(other) => {
            return Err(vec![found_diag(Span::detached(), &["string"], other)])
        }
        None => EcoString::default(),
    };

    for (key, _value) in args.named.iter() {
        match key.as_str() {
            "lang" | "block" | "tab-size" | "align" | "theme" => {}
            other => return Err(vec![unexpected_named_diag(Span::detached(), other)]),
        }
    }

    let lang = match args.named.get("lang") {
        Some(Value::Str(s)) => Some(s.clone()),
        Some(Value::None) | None => None,
        Some(v) => {
            return Err(vec![found_diag(Span::detached(), &["string", "none"], v)]);
        }
    };

    let block = match args.named.get("block") {
        Some(Value::Bool(b)) => *b,
        Some(Value::None) | None => false,
        Some(other) => {
            return Err(vec![found_diag(Span::detached(), &["boolean"], other)])
        }
    };

    use crate::entities::elements::raw::{RawElem, RAW_SET_BLOCK, RAW_SET_LANG};
    let mut set_fields = 0;
    if matches!(args.named.get("block"), Some(Value::Bool(_))) {
        set_fields |= RAW_SET_BLOCK;
    }
    if args.named.contains_key("lang") {
        set_fields |= RAW_SET_LANG;
    }
    let options = raw_options(args)?;
    Ok(Value::Content(Content::Raw(std::sync::Arc::new(RawElem {
        text,
        lang,
        block,
        set_fields,
        options,
    }))))
}

/// `tab-size`, `align` and `theme` of a `raw` call or `set raw`.
pub(crate) fn raw_options(
    args: &Args,
) -> SourceResult<crate::entities::elements::raw::RawOptions> {
    use crate::compiler::eval::operators::error_formatting::vanilla_type_name;
    use crate::entities::layout_types::Align2D;
    let mut options = crate::entities::elements::raw::RawOptions::default();
    let span = |name: &str| crate::compiler::stdlib::layout::named_value_span(args, name);
    if let Some(value) = args.named.get("tab-size") {
        options.tab_size = Some(match value {
            Value::Int(size) if *size >= 0 => *size as usize,
            Value::Int(_) => {
                return Err(vec![key_diag(
                    span("tab-size"),
                    MessageKey::NumberMustBeAtLeastZero,
                    vec![],
                )])
            }
            other => return Err(vec![found_diag(span("tab-size"), &["integer"], other)]),
        });
    }
    if let Some(value) = args.named.get("align") {
        options.align = Some(match value {
            Value::Align(Align2D { h: Some(h), v: None }) => *h,
            other => return Err(vec![found_diag(span("align"), &["alignment"], other)]),
        });
    }
    if let Some(value) = args.named.get("theme") {
        options.theme_none = Some(match value {
            Value::None => true,
            Value::Auto => false,
            // Loading a theme file is I/O, which the core does not do.
            other => {
                return Err(vec![key_diag(
                    span("theme"),
                    MessageKey::ThemeFilesUnsupported,
                    vec![MessageArg::Type(vanilla_type_name(other).to_string())],
                )])
            }
        });
    }
    Ok(options)
}

// ── `heading()` — função nativa + selector para show rules (P451) ───────────

/// `link(url, body)` — hiperligação (P422).
///
/// - 1º arg posicional: URL (`Str`).
/// - 2º arg posicional opcional: body (`Content`). Se omitido, o body é o
///   próprio URL como texto.
/// - Named args não suportados.
pub fn native_link(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    crate::compiler::stdlib::expect_no_named(&args.named)?;
    let url = match args.items.first() {
        Some(Value::Str(s)) if !s.is_empty() => s.clone(),
        Some(Value::Str(_)) => {
            return Err(vec![key_diag(
                Span::detached(),
                MessageKey::UrlMustNotBeEmpty,
                vec![],
            )])
        }
        Some(other) => {
            return Err(vec![found_diag(
                Span::detached(),
                &["string", "dictionary", "location", "label"],
                other,
            )])
        }
        None => return Err(vec![missing_arg_diag(Span::detached(), "destination")]),
    };

    let body = match args.items.get(1) {
        Some(Value::Content(c)) => c.clone(),
        Some(other) => {
            return Err(vec![found_diag(Span::detached(), &["content"], other)])
        }
        None => Content::text(url.as_str()),
    };

    Ok(Value::Content(Content::link(url, body)))
}

#[cfg(test)]
mod none_body_tests {
    use super::*;
    use crate::entities::font_book::FontBook;
    use crate::entities::source::Source;
    use crate::entities::world_types::{
        Bytes, Datetime, FileError, FileResult, Font, Library,
    };

    struct NullWorld(Library, FontBook);

    impl crate::contracts::world::World for NullWorld {
        fn library(&self) -> &Library {
            &self.0
        }
        fn book(&self) -> &FontBook {
            &self.1
        }
        fn main(&self) -> FileId {
            FileId::from_raw(std::num::NonZeroU16::new(1).unwrap())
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
    fn strong_and_emph_accept_none_as_empty_content() {
        let world = NullWorld(Library::new(), FontBook::new());
        let args = Args::positional(vec![Value::None]);
        let mut ctx = EvalContext::new();
        let file = FileId::from_raw(std::num::NonZeroU16::new(1).unwrap());
        assert_eq!(
            native_strong(&mut ctx, &args, &world, file).unwrap(),
            Value::Content(Content::strong(Content::Empty))
        );
        assert!(native_emph(&mut ctx, &args, &world, file).is_ok());
    }
}

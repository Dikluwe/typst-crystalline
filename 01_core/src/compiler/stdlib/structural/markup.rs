//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/structural/markup.md
//! @prompt-hash 8e328ecc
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

/// The horizontal alignment of raw lines.
pub(in crate::compiler) fn raw_align(
    value: &Value,
    span: Span,
) -> SourceResult<crate::entities::layout_types::HAlign> {
    let Value::Align(align) = value else {
        return Err(vec![found_diag(span, &["alignment"], value)]);
    };
    align.h.filter(|_| align.v.is_none()).ok_or_else(|| {
        vec![key_diag(
            span,
            MessageKey::ExpectedHorizontalAlignment,
            vec![MessageArg::Repr(crate::compiler::eval::repr::repr_value(value))],
        )]
    })
}

/// `tab-size`, `align` and `theme` of a `raw` call or `set raw`.
pub(crate) fn raw_options(
    args: &Args,
) -> SourceResult<crate::entities::elements::raw::RawOptions> {
    use crate::compiler::eval::operators::error_formatting::vanilla_type_name;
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
        options.align = Some(raw_align(value, span("align"))?);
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

/// `link(dest, body)` — hiperligação (P422).
///
/// - 1º arg posicional: destino — URL (`Str`), label, location ou dicionário
///   `(page:, x:, y:)`.
/// - 2º arg posicional: body. Só pode ser omitido para um URL, caso em que é
///   o próprio URL como texto.
/// - Named args não suportados.
pub fn native_link(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    use crate::entities::elements::link::{LinkDest, LinkElem};
    crate::compiler::stdlib::expect_no_named(&args.named)?;
    let dest = match args.items.first() {
        Some(value) => link_dest(value)?,
        None => return Err(vec![missing_arg_diag(Span::detached(), "destination")]),
    };

    let body = match (args.items.get(1), &dest) {
        (Some(Value::Content(c)), _) => c.clone(),
        (Some(Value::Str(s)), _) => Content::text(s.as_str()),
        (Some(other), _) => {
            return Err(vec![found_diag(Span::detached(), &["content"], other)])
        }
        (None, LinkDest::Url(url)) => Content::text(url.as_str()),
        (None, LinkDest::Label(_) | LinkDest::Position(_) | LinkDest::Location(_)) => {
            return Err(vec![missing_arg_diag(Span::detached(), "body")])
        }
    };

    Ok(Value::Content(Content::Link(std::sync::Arc::new(LinkElem { dest, body }))))
}

fn link_dest(value: &Value) -> SourceResult<crate::entities::elements::link::LinkDest> {
    use crate::entities::elements::link::LinkDest;
    match value {
        Value::Str(s) if s.is_empty() => {
            Err(vec![key_diag(Span::detached(), MessageKey::UrlMustNotBeEmpty, vec![])])
        }
        Value::Str(s) => Ok(LinkDest::Url(s.clone())),
        Value::Label(label) => Ok(LinkDest::Label(label.clone())),
        Value::Location(location) => Ok(LinkDest::Location(*location)),
        Value::Dict(dict) => link_position(dict).map(LinkDest::Position),
        other => Err(vec![found_diag(
            Span::detached(),
            &["string", "dictionary", "location", "label"],
            other,
        )]),
    }
}

fn link_position(
    dict: &indexmap::IndexMap<EcoString, Value, rustc_hash::FxBuildHasher>,
) -> SourceResult<crate::entities::position::Position> {
    use crate::entities::layout_types::{Point, Pt};
    let take = |key: &str| {
        dict.get(key).ok_or_else(|| {
            vec![key_diag(
                Span::detached(),
                MessageKey::DictMissingKey,
                vec![MessageArg::Repr(format!("{key:?}"))],
            )]
        })
    };
    let page = match take("page")? {
        Value::Int(n) => usize::try_from(*n)
            .ok()
            .and_then(std::num::NonZeroUsize::new)
            .ok_or_else(|| {
            vec![key_diag(Span::detached(), MessageKey::NumberMustBePositive, vec![])]
        })?,
        other => return Err(vec![found_diag(Span::detached(), &["integer"], other)]),
    };
    let length = |key: &str| match take(key)? {
        Value::Length(length) => Ok(Pt(length.abs.to_pt())),
        other => Err(vec![found_diag(Span::detached(), &["length"], other)]),
    };
    let x = length("x")?;
    let y = length("y")?;
    let extra: Vec<String> = dict
        .keys()
        .filter(|key| !matches!(key.as_str(), "page" | "x" | "y"))
        .map(|key| key.to_string())
        .collect();
    if !extra.is_empty() {
        return Err(vec![crate::compiler::stdlib::unexpected_keys_diag(
            Span::detached(),
            &extra,
            &["page", "x", "y"],
        )]);
    }
    Ok(crate::entities::position::Position { page, point: Point { x, y } })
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

    fn link_dest(items: Vec<Value>) -> SourceResult<Value> {
        let world = NullWorld(Library::new(), FontBook::new());
        let mut ctx = EvalContext::new();
        let file = FileId::from_raw(std::num::NonZeroU16::new(1).unwrap());
        native_link(&mut ctx, &Args::positional(items), &world, file).map(|value| {
            match value {
                Value::Content(content) => {
                    content.get_field("dest").expect("link has a destination")
                }
                other => panic!("expected content, got {other:?}"),
            }
        })
    }

    fn position(entries: &[(&str, Value)]) -> Value {
        Value::Dict(entries.iter().map(|(k, v)| ((*k).into(), v.clone())).collect())
    }

    fn pt(v: f64) -> Value {
        Value::Length(crate::entities::layout_types::Length::pt(v))
    }

    #[test]
    fn link_accepts_internal_destinations() {
        let body = Value::Content(Content::text("go"));
        let label = Value::Label(crate::entities::label::Label("hey".into()));
        assert_eq!(link_dest(vec![label.clone(), body.clone()]).unwrap(), label);
        let location =
            Value::Location(crate::entities::location::Location::from_raw(0x51));
        assert_eq!(link_dest(vec![location.clone(), body.clone()]).unwrap(), location);
        let page = position(&[("page", Value::Int(1)), ("x", pt(10.0)), ("y", pt(20.0))]);
        assert_eq!(link_dest(vec![page.clone(), body.clone()]).unwrap(), page);
        assert_eq!(
            link_dest(vec![Value::Str("https://x".into())]).unwrap(),
            Value::Str("https://x".into())
        );
    }

    #[test]
    fn link_internal_destinations_require_a_body_and_valid_position() {
        let describe = |items| link_dest(items).unwrap_err()[0].described();
        let label = Value::Label(crate::entities::label::Label("hey".into()));
        assert_eq!(describe(vec![label]), "MissingArgument(body)");
        let body = Value::Content(Content::text("go"));
        assert_eq!(
            describe(vec![
                position(&[("page", Value::Int(1)), ("x", pt(1.0))]),
                body.clone()
            ]),
            "DictMissingKey(\"y\")"
        );
        assert_eq!(
            describe(vec![
                position(&[("page", Value::Int(0)), ("x", pt(1.0)), ("y", pt(1.0))]),
                body.clone()
            ]),
            "NumberMustBePositive"
        );
        assert!(describe(vec![
            position(&[
                ("page", Value::Int(1)),
                ("x", pt(1.0)),
                ("y", pt(1.0)),
                ("z", pt(1.0))
            ]),
            body
        ])
        .starts_with("UnexpectedKeyValid"));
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

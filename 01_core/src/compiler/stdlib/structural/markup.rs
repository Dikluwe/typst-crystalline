//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/structural/markup.md
//! @prompt-hash 2a52d0ab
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
    world: &dyn crate::contracts::world::World,
    current_file: FileId,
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
            "lang" | "block" | "tab-size" | "align" | "theme" | "syntaxes" => {}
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
    let mut options = raw_options(args)?;
    let span = |name: &str| crate::compiler::stdlib::layout::named_value_span(args, name);
    if let Some(value) = args.named.get("syntaxes") {
        options.syntaxes =
            Some(raw_syntax_sources(value, span("syntaxes"), world, current_file)?);
    }
    if let Some(value) = args.named.get("theme") {
        options.theme = raw_theme_source(value, span("theme"), world, current_file)?;
    }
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
        options.theme_none = Some(matches!(value, Value::None));
    }
    Ok(options)
}

/// The bytes of a syntax or theme source: a file read through the world, or bytes.
fn raw_source_data(
    value: &Value,
    span: Span,
    world: &dyn crate::contracts::world::World,
    current_file: FileId,
) -> SourceResult<(std::sync::Arc<Vec<u8>>, Option<String>)> {
    if let Value::Bytes(bytes) = value {
        return Ok((std::sync::Arc::new(bytes.as_slice().to_vec()), None));
    }
    let at = |errors: Vec<crate::entities::source_result::SourceDiagnostic>| {
        errors
            .into_iter()
            .map(|mut error| {
                if error.span.is_detached() {
                    error.span = span;
                }
                error
            })
            .collect::<Vec<_>>()
    };
    crate::compiler::stdlib::read_path_value(value, world, current_file)
        .map(|(path, data)| (data, Some(path.vpath().get_with_slash().to_string())))
        .map_err(at)
}

#[comemo::memoize]
pub(crate) fn decode_raw_syntax(
    text: &str,
) -> Result<std::sync::Arc<syntect::parsing::SyntaxSet>, EcoString> {
    let definition = syntect::parsing::SyntaxDefinition::load_from_str(text, false, None)
        .map_err(|error| EcoString::from(error.to_string()))?;
    let mut builder = syntect::parsing::SyntaxSetBuilder::new();
    builder.add(definition);
    Ok(std::sync::Arc::new(builder.build()))
}

#[comemo::memoize]
pub(crate) fn decode_raw_theme(
    data: &[u8],
) -> Result<std::sync::Arc<syntect::highlighting::Theme>, EcoString> {
    syntect::highlighting::ThemeSet::load_from_reader(&mut ThemeBytes {
        data,
        position: 0,
    })
    .map(std::sync::Arc::new)
    .map_err(|error| EcoString::from(error.to_string()))
}

/// A reader over theme bytes already in memory, for the plist parser.
struct ThemeBytes<'a> {
    data: &'a [u8],
    position: usize,
}

impl std::io::Read for ThemeBytes<'_> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let rest = self.data.get(self.position..).unwrap_or_default();
        let count = rest.len().min(buf.len());
        buf[..count].copy_from_slice(&rest[..count]);
        self.position += count;
        Ok(count)
    }
}

impl std::io::BufRead for ThemeBytes<'_> {
    fn fill_buf(&mut self) -> std::io::Result<&[u8]> {
        Ok(self.data.get(self.position..).unwrap_or_default())
    }

    fn consume(&mut self, amount: usize) {
        self.position = (self.position + amount).min(self.data.len());
    }
}

impl std::io::Seek for ThemeBytes<'_> {
    fn seek(&mut self, to: std::io::SeekFrom) -> std::io::Result<u64> {
        let length = self.data.len() as i128;
        let target = match to {
            std::io::SeekFrom::Start(offset) => i128::from(offset),
            std::io::SeekFrom::End(offset) => length + i128::from(offset),
            std::io::SeekFrom::Current(offset) => {
                self.position as i128 + i128::from(offset)
            }
        };
        let position = usize::try_from(target.clamp(0, length)).unwrap_or_default();
        self.position = position;
        Ok(position as u64)
    }
}

fn failed_to_parse(
    what: &str,
    reason: EcoString,
    span: Span,
) -> Vec<crate::entities::source_result::SourceDiagnostic> {
    vec![key_diag(
        span,
        MessageKey::FailedToParse,
        vec![
            MessageArg::Name(what.to_string()),
            MessageArg::External(reason.to_string()),
        ],
    )]
}

/// The syntax files of a `syntaxes` value, loaded and parsed.
pub(crate) fn raw_syntax_sources(
    value: &Value,
    span: Span,
    world: &dyn crate::contracts::world::World,
    current_file: FileId,
) -> SourceResult<Vec<crate::entities::elements::raw::RawSource>> {
    let items: Vec<&Value> = match value {
        Value::Str(_) | Value::Path(_) | Value::Bytes(_) => vec![value],
        Value::Array(items) => {
            if let Some(other) = items.iter().find(|item| {
                !matches!(item, Value::Str(_) | Value::Path(_) | Value::Bytes(_))
            }) {
                return Err(vec![found_diag(span, &["path", "string", "bytes"], other)]);
            }
            items.iter().collect()
        }
        other => {
            return Err(vec![found_diag(
                span,
                &["path", "string", "bytes", "array"],
                other,
            )])
        }
    };
    items
        .into_iter()
        .map(|item| {
            let (data, path) = raw_source_data(item, span, world, current_file)?;
            let text = std::str::from_utf8(&data).map_err(|error| {
                let valid = error.valid_up_to();
                let mut errors = match &path {
                    Some(path) => crate::compiler::stdlib::loading::not_valid_utf8_diags(
                        &data, valid, path,
                    ),
                    None => {
                        let (line, column) =
                            crate::compiler::stdlib::loading::vanilla_line_col(
                                &data[..valid],
                            );
                        vec![key_diag(
                            span,
                            MessageKey::BytesNotValidUtf8At,
                            vec![
                                MessageArg::Int(line as i64),
                                MessageArg::Int(column as i64),
                            ],
                        )]
                    }
                };
                for error in &mut errors {
                    error.span = span;
                }
                errors
            })?;
            decode_raw_syntax(text)
                .map_err(|reason| failed_to_parse("syntax", reason, span))?;
            Ok(crate::entities::elements::raw::RawSource { source: item.clone(), data })
        })
        .collect()
}

/// The theme file of a `theme` value, loaded and parsed; `none` and `auto` give none.
pub(crate) fn raw_theme_source(
    value: &Value,
    span: Span,
    world: &dyn crate::contracts::world::World,
    current_file: FileId,
) -> SourceResult<Option<crate::entities::elements::raw::RawSource>> {
    match value {
        Value::None | Value::Auto => Ok(None),
        Value::Str(_) | Value::Path(_) | Value::Bytes(_) => {
            let (data, _) = raw_source_data(value, span, world, current_file)?;
            decode_raw_theme(&data)
                .map_err(|reason| failed_to_parse("theme", reason, span))?;
            Ok(Some(crate::entities::elements::raw::RawSource {
                source: value.clone(),
                data,
            }))
        }
        other => Err(vec![found_diag(
            span,
            &["path", "string", "bytes", "none", "auto"],
            other,
        )]),
    }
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

//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/figure_image.md
//! @prompt-hash b73d0ee2
//! @layer L1
//! @updated 2026-04-23
//!
//! Funções nativas de composição visual (figure, image).
//! Extraído de `stdlib.rs` no Passo 96.5 conforme ADR-0037.

use crate::compiler::eval::repr::repr_value;
use crate::compiler::eval::EvalContext;
use crate::compiler::stdlib::{
    check_numbering_pattern, expected_diag, found_diags, key_diags, missing_arg_diags,
    positional_named_diag, unexpected_arg_diag, unexpected_arg_diags,
    unexpected_named_diag, unexpected_named_diags,
};
use crate::entities::args::Args;
use crate::entities::content::Content;
use crate::entities::elements::figure_caption::CaptionPosition;
use crate::entities::file_id::FileId;
use crate::entities::image_format::{detect_image_format, ImageFormat};
use crate::entities::layout_types::{Align2D, VAlign};
use crate::entities::ptr_eq_arc::PtrEqArc;
use crate::entities::source_result::{
    Message, MessageArg, MessageKey, SourceDiagnostic, SourceResult,
};
use crate::entities::span::Span;
use crate::entities::value::Value;
use ecow::EcoString;

fn figure_argument_value_span(args: &Args, name: Option<&str>) -> Span {
    let occurrence = args.occurrences.as_ref().and_then(|occurrences| {
        if let Some(name) = name {
            occurrences.iter().rev().find(|arg| arg.name.as_deref() == Some(name))
        } else {
            occurrences.iter().find(|arg| arg.name.is_none())
        }
    });
    occurrence.map_or(args.span, |arg| arg.value_span.or(arg.span).or(args.span))
}

/// The error of a type that does not have a constructor.
fn no_constructor(name: &str) -> Message {
    Message::new(
        MessageKey::TypeHasNoConstructor,
        vec![MessageArg::Type(name.to_string())],
    )
}

fn caption_content_value(value: &Value, span: Span) -> SourceResult<Content> {
    match value {
        Value::Content(body) => Ok(body.clone()),
        Value::LocatedContent(body, location) => Ok(Content::Located(
            std::sync::Arc::new(crate::entities::content::LocatedContent {
                body: body.content().clone(),
                location: *location,
            }),
        )),
        Value::Str(text) => Ok(Content::text(text.as_str())),
        Value::Symbol(symbol) => Ok(Content::Symbol(symbol.value.clone())),
        Value::None => Ok(Content::Empty),
        other => Err(found_diags(span, &["content"], other)),
    }
}

/// Construct lexical Figure arguments; occurrence preparation resolves kind/styles.
pub fn native_figure(
    ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    let _ = ctx;
    let value_span = |name: Option<&str>| figure_argument_value_span(args, name);
    let body = match args.items.first() {
        Some(Value::Content(c)) => c.clone(),
        Some(Value::LocatedContent(c, _)) => c.content().clone(),
        Some(Value::Str(s)) => Content::text(s.as_str()),
        Some(Value::Symbol(s)) => Content::Symbol(s.value.clone()),
        Some(Value::None) => Content::Empty,
        Some(other) => {
            return Err(found_diags(value_span(None), &["content"], other));
        }
        None => {
            return Err(missing_arg_diags(Span::detached(), "body"));
        }
    };

    // Keep the existing caption body extraction; reject invalid casts explicitly.
    let caption = match args.named.get("caption") {
        None | Some(Value::None) => None,
        // The caption's own position travels with its body.
        Some(Value::Content(Content::FigureCaption(fc))) => Some(match fc.position {
            Some(position) => Content::styled(
                fc.body.clone(),
                crate::entities::style::Styles::new().push_custom(
                    "figure.caption.own-position",
                    Value::Bool(
                        position
                            == crate::entities::elements::figure_caption::CaptionPosition::Top,
                    ),
                ),
            ),
            None => fc.body.clone(),
        }),
        Some(Value::Content(c)) => Some(c.clone()),
        Some(Value::LocatedContent(c, _)) => Some(c.content().clone()),
        Some(Value::Str(s)) => Some(Content::text(s.as_str())),
        Some(Value::Symbol(s)) => Some(Content::Symbol(s.value.clone())),
        Some(other) => {
            return Err(found_diags(value_span(Some("caption")), &["content", "none"], other));
        }
    };

    let kind = match args.named.get("kind") {
        Some(Value::Str(s)) => {
            Some(Some(crate::entities::elements::figure::FigureKind::Name(s.clone())))
        }
        None => None,
        Some(Value::Auto) => Some(None),
        Some(Value::Func(function)) => {
            let is_element = function.element_name().is_some()
                || crate::compiler::eval::bindings::native_element_fields(function)
                    .is_some();
            if !is_element {
                return Err(key_diags(
                    value_span(Some("kind")),
                    MessageKey::ExpectedElement,
                    vec![],
                ));
            }
            Some(Some(crate::entities::elements::figure::FigureKind::Element(
                function.clone(),
            )))
        }
        Some(Value::Type(ty)) => {
            let message = match ty {
                crate::entities::value::Type::Int
                | crate::entities::value::Type::Float
                | crate::entities::value::Type::Str
                | crate::entities::value::Type::Array
                | crate::entities::value::Type::Dictionary
                | crate::entities::value::Type::Datetime
                | crate::entities::value::Type::Stroke
                | crate::entities::value::Type::Regex
                | crate::entities::value::Type::Tiling
                | crate::entities::value::Type::Bytes
                | crate::entities::value::Type::Decimal
                | crate::entities::value::Type::Duration
                | crate::entities::value::Type::Version
                | crate::entities::value::Type::Selector
                | crate::entities::value::Type::Symbol
                | crate::entities::value::Type::Arguments
                | crate::entities::value::Type::State
                | crate::entities::value::Type::Counter
                | crate::entities::value::Type::Label
                | crate::entities::value::Type::Path
                | crate::entities::value::Type::Type
                | crate::entities::value::Type::SpotColorant => {
                    Message::new(MessageKey::ExpectedElement, vec![])
                }
                crate::entities::value::Type::Bool => no_constructor("boolean"),
                crate::entities::value::Type::Relative => {
                    no_constructor("relative length")
                }
                crate::entities::value::Type::None
                | crate::entities::value::Type::Auto
                | crate::entities::value::Type::Module
                | crate::entities::value::Type::Function
                | crate::entities::value::Type::Content
                | crate::entities::value::Type::Length
                | crate::entities::value::Type::Ratio
                | crate::entities::value::Type::Angle
                | crate::entities::value::Type::Color
                | crate::entities::value::Type::Fraction
                | crate::entities::value::Type::Alignment
                | crate::entities::value::Type::Gradient
                | crate::entities::value::Type::Direction
                | crate::entities::value::Type::Location => no_constructor(ty.name()),
            };
            return Err(vec![SourceDiagnostic::error(value_span(Some("kind")), message)]);
        }
        Some(Value::Symbol(symbol)) => {
            let value = symbol.value.as_str();
            let callable =
                crate::compiler::stdlib::structural::is_known_math_accent(value)
                    || crate::compiler::stdlib::structural::is_callable_lr_symbol(value);
            let message = if callable {
                Message::new(MessageKey::ExpectedElement, vec![])
            } else {
                Message::new(
                    MessageKey::SymbolNotCallable,
                    vec![MessageArg::Text(value.to_string())],
                )
            };
            return Err(vec![SourceDiagnostic::error(value_span(Some("kind")), message)]);
        }
        Some(
            other @ (Value::None
            | Value::Bool(..)
            | Value::Int(..)
            | Value::Float(..)
            | Value::Array(..)
            | Value::Dict(..)
            | Value::Module(..)
            | Value::Datetime(..)
            | Value::Content(..)
            | Value::LocatedContent(..)
            | Value::Length(..)
            | Value::Relative(..)
            | Value::Ratio(..)
            | Value::Angle(..)
            | Value::Color(..)
            | Value::Stroke(..)
            | Value::Fraction(..)
            | Value::Align(..)
            | Value::Location(..)
            | Value::Gradient(..)
            | Value::Regex(..)
            | Value::Tiling(..)
            | Value::Bytes(..)
            | Value::Decimal(..)
            | Value::Duration(..)
            | Value::Version(..)
            | Value::Selector(..)
            | Value::Args(..)
            | Value::State(..)
            | Value::Counter(..)
            | Value::Label(..)
            | Value::Dir(..)
            | Value::Path(..)
            | Value::SpotColorant(..)),
        ) => {
            return Err(found_diags(
                value_span(Some("kind")),
                &["function", "string", "auto"],
                other,
            ));
        }
    };

    use crate::entities::elements::figure::{FigureElem, FigureSupplement};
    let supplement = match args.named.get("supplement") {
        None => None,
        Some(Value::Auto) => Some(FigureSupplement::Auto),
        Some(Value::None) => Some(FigureSupplement::None),
        Some(Value::Func(function)) => Some(FigureSupplement::Func {
            function: function.clone(),
            span: value_span(Some("supplement")),
        }),
        Some(
            value @ (Value::Content(_)
            | Value::LocatedContent(_, _)
            | Value::Str(_)
            | Value::Symbol(_)),
        ) => Some(FigureSupplement::Content(caption_content_value(
            value,
            value_span(Some("supplement")),
        )?)),
        Some(
            value @ (Value::Bool(..)
            | Value::Int(..)
            | Value::Float(..)
            | Value::Array(..)
            | Value::Dict(..)
            | Value::Module(..)
            | Value::Datetime(..)
            | Value::Length(..)
            | Value::Relative(..)
            | Value::Ratio(..)
            | Value::Angle(..)
            | Value::Color(..)
            | Value::Stroke(..)
            | Value::Fraction(..)
            | Value::Align(..)
            | Value::Location(..)
            | Value::Gradient(..)
            | Value::Regex(..)
            | Value::Tiling(..)
            | Value::Bytes(..)
            | Value::Decimal(..)
            | Value::Duration(..)
            | Value::Version(..)
            | Value::Selector(..)
            | Value::Args(..)
            | Value::State(..)
            | Value::Counter(..)
            | Value::Label(..)
            | Value::Dir(..)
            | Value::Path(..)
            | Value::Type(..)
            | Value::SpotColorant(..)),
        ) => {
            return Err(found_diags(
                value_span(Some("supplement")),
                &["content", "function", "none", "auto"],
                value,
            ));
        }
    };
    let numbering = match args.named.get("numbering") {
        None => None,
        Some(value @ (Value::Str(_) | Value::Func(_) | Value::None)) => {
            check_numbering_pattern(value, value_span(Some("numbering")))?;
            Some(value.clone())
        }
        Some(
            value @ (Value::Bool(..)
            | Value::Int(..)
            | Value::Float(..)
            | Value::Array(..)
            | Value::Dict(..)
            | Value::Module(..)
            | Value::Datetime(..)
            | Value::Content(..)
            | Value::LocatedContent(..)
            | Value::Auto
            | Value::Length(..)
            | Value::Relative(..)
            | Value::Ratio(..)
            | Value::Angle(..)
            | Value::Color(..)
            | Value::Stroke(..)
            | Value::Fraction(..)
            | Value::Align(..)
            | Value::Location(..)
            | Value::Gradient(..)
            | Value::Regex(..)
            | Value::Tiling(..)
            | Value::Bytes(..)
            | Value::Decimal(..)
            | Value::Duration(..)
            | Value::Version(..)
            | Value::Selector(..)
            | Value::Symbol(..)
            | Value::Args(..)
            | Value::State(..)
            | Value::Counter(..)
            | Value::Label(..)
            | Value::Dir(..)
            | Value::Path(..)
            | Value::Type(..)
            | Value::SpotColorant(..)),
        ) => {
            return Err(found_diags(
                value_span(Some("numbering")),
                &["string", "function", "none"],
                value,
            ));
        }
    };
    let placement = args
        .named
        .get("placement")
        .map(|value| {
            crate::compiler::realize::figure::placement_from_value(
                value,
                value_span(Some("placement")),
            )
        })
        .transpose()?;
    let mut positional = 0usize;
    for occurrence in args.occurrence_sequence() {
        if let Some(name) = occurrence.name {
            if !matches!(
                name.as_str(),
                "caption"
                    | "kind"
                    | "supplement"
                    | "numbering"
                    | "placement"
                    | "scope"
                    | "gap"
                    | "outlined"
                    | "alt"
            ) {
                let diagnostic = if name.as_str() == "body" {
                    positional_named_diag(occurrence.span.or(args.span), "body")
                } else {
                    unexpected_arg_diag(occurrence.span.or(args.span))
                };
                return Err(vec![diagnostic]);
            }
        } else {
            positional += 1;
            if positional > 1 {
                return Err(unexpected_arg_diags(occurrence.span.or(args.span)));
            }
        }
    }
    let figure = Content::Figure(std::sync::Arc::new(FigureElem {
        placement,
        resolved_placement: None,
        body,
        caption,
        kind,
        resolved_kind: None,
        supplement,
        resolved_supplement: None,
    }));
    // `numbering`, `gap` and `outlined` travel as the figure's own styles.
    let mut styles = crate::entities::style::Styles::new();
    let mut own = false;
    if let Some(value) = numbering {
        styles = styles.push_custom("figure.numbering", value);
        own = true;
    }
    if let Some(value) = args.named.get("scope") {
        crate::compiler::realize::figure::scope_from_value(
            value,
            value_span(Some("scope")),
        )?;
        styles = styles.push_custom("figure.scope", value.clone());
        own = true;
    }
    for name in ["gap", "outlined", "alt"] {
        if let Some(value) = args.named.get(name) {
            let (valid, expected): (bool, &[&str]) = match name {
                "gap" => (matches!(value, Value::Length(_)), &["length"]),
                "alt" => {
                    (matches!(value, Value::Str(_) | Value::None), &["string", "none"])
                }
                _ => (matches!(value, Value::Bool(_)), &["boolean"]),
            };
            if !valid {
                return Err(found_diags(value_span(Some(name)), expected, value));
            }
            styles = styles.push_custom(format!("figure.{name}"), value.clone());
            own = true;
        }
    }
    Ok(Value::Content(if own {
        Content::styled(Box::new(figure), styles)
    } else {
        figure
    }))
}

// ── P1473 — `figure.caption(body, position?, separator?)` ───────────────────

/// The outer vertical alignment of a caption.
pub(in crate::compiler) fn caption_position(
    value: &Value,
    span: Span,
) -> SourceResult<CaptionPosition> {
    let Value::Align(align) = value else {
        return Err(found_diags(span, &["alignment"], value));
    };
    match align {
        Align2D { h: None, v: Some(VAlign::Top) } => Ok(CaptionPosition::Top),
        Align2D { h: None, v: Some(VAlign::Bottom) } => Ok(CaptionPosition::Bottom),
        _ => Err(key_diags(
            span,
            MessageKey::ExpectedTopBottomFound,
            vec![MessageArg::Repr(repr_value(value))],
        )),
    }
}

/// `figure.caption(body, position?, separator?)` — constructor qualificado,
/// escopo reduzido (construção sem síntese). `body` é `Content` posicional
/// obrigatório; `position` é um valor de alinhamento (`Value::Align`,
/// restrito à componente vertical `top`/`bottom` — **não** `Str`; medido
/// na integração, `figure.caption(x, position: "top")` é rejeitado no
/// vanilla com `expected alignment, found string`); `separator` é
/// `Content` nomeado opcional. Nenhum dos dois nomeados tem efeito de
/// layout nesta fatia — ficam preservados na entidade, sem síntese
/// (`kind`/`supplement`/`numbering`/`counter`) nem `.realize()`. Ver
/// `compiler/stdlib/figure_image.md` §P1473.
pub fn native_figure_caption(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    for key in args.named.keys() {
        if !matches!(key.as_str(), "position" | "separator") {
            let diagnostic = if key.as_str() == "body" {
                positional_named_diag(Span::detached(), "body")
            } else {
                unexpected_named_diag(Span::detached(), key)
            };
            return Err(vec![diagnostic]);
        }
    }
    if args.items.len() > 1 {
        return Err(unexpected_arg_diags(Span::detached()));
    }
    let body = match args.items.first() {
        Some(value) => {
            caption_content_value(value, figure_argument_value_span(args, None))?
        }
        None => {
            return Err(missing_arg_diags(Span::detached(), "body"));
        }
    };
    let position = args
        .named
        .get("position")
        .map(|value| {
            caption_position(value, figure_argument_value_span(args, Some("position")))
        })
        .transpose()?;
    let separator = match args.named.get("separator") {
        None => None,
        Some(value) => Some(caption_content_value(
            value,
            figure_argument_value_span(args, Some("separator")),
        )?),
    };
    Ok(Value::Content(Content::figure_caption(body, position, separator)))
}

// ── `image()` — carregamento de imagens do disco (Passo 71, DEBT-24) ─────────

enum RequestedFormat {
    Auto,
    Fixed(ImageFormat),
    Pdf,
    Pixel(PixelFormat),
}

struct PixelFormat {
    channels: u32,
    color_type: u8,
    width: u32,
    height: u32,
}

fn requested_image_format(args: &Args) -> SourceResult<RequestedFormat> {
    let span = figure_argument_value_span(args, Some("format"));
    let formats = [
        "\"png\"",
        "\"jpg\"",
        "\"gif\"",
        "\"webp\"",
        "dictionary",
        "\"svg\"",
        "\"pdf\"",
        "auto",
    ];
    match args.named.get("format") {
        None | Some(Value::Auto) => Ok(RequestedFormat::Auto),
        Some(Value::Str(name)) => Ok(match name.as_str() {
            "png" => RequestedFormat::Fixed(ImageFormat::Png),
            "jpg" => RequestedFormat::Fixed(ImageFormat::Jpeg),
            "gif" => RequestedFormat::Fixed(ImageFormat::Gif),
            "webp" => RequestedFormat::Fixed(ImageFormat::WebP),
            "svg" => RequestedFormat::Fixed(ImageFormat::Svg),
            "pdf" => RequestedFormat::Pdf,
            _ => return Err(vec![expected_diag(span, &formats)]),
        }),
        Some(Value::Dict(dict)) => {
            let valid = ["encoding", "width", "height"];
            if let Some(key) = dict.keys().find(|key| !valid.contains(&key.as_str())) {
                return Err(vec![crate::compiler::stdlib::unexpected_key_diag(
                    span, key, &valid,
                )]);
            }
            let field = |name: &str| {
                dict.get(name).ok_or_else(|| {
                    key_diags(
                        span,
                        MessageKey::DictMissingKey,
                        vec![MessageArg::Repr(format!("{name:?}"))],
                    )
                })
            };
            let encodings = ["\"rgb8\"", "\"rgba8\"", "\"luma8\"", "\"lumaa8\""];
            let (channels, color_type) = match field("encoding")? {
                Value::Str(encoding) => match encoding.as_str() {
                    "rgb8" => (3, 2),
                    "rgba8" => (4, 6),
                    "luma8" => (1, 0),
                    "lumaa8" => (2, 4),
                    _ => return Err(vec![expected_diag(span, &encodings)]),
                },
                other => return Err(found_diags(span, &encodings, other)),
            };
            let dimension = |name: &str| match field(name)? {
                Value::Int(value) => u32::try_from(*value).map_err(|_| {
                    key_diags(span, MessageKey::PixelDimensionsTooLarge, vec![])
                }),
                other => Err(found_diags(span, &["integer"], other)),
            };
            Ok(RequestedFormat::Pixel(PixelFormat {
                channels,
                color_type,
                width: dimension("width")?,
                height: dimension("height")?,
            }))
        }
        Some(other) => Err(found_diags(span, &formats, other)),
    }
}

fn validate_image_scaling(args: &Args) -> SourceResult<()> {
    let accepted = ["\"smooth\"", "\"pixelated\"", "auto"];
    let span = figure_argument_value_span(args, Some("scaling"));
    match args.named.get("scaling") {
        None | Some(Value::Auto) => Ok(()),
        Some(Value::Str(name)) if matches!(name.as_str(), "smooth" | "pixelated") => {
            Ok(())
        }
        Some(Value::Str(_)) => Err(vec![expected_diag(span, &accepted)]),
        Some(other) => Err(found_diags(span, &accepted, other)),
    }
}

impl PixelFormat {
    fn encode_png(&self, data: &[u8], span: Span) -> SourceResult<Vec<u8>> {
        if self.width == 0 || self.height == 0 {
            return Err(key_diags(span, MessageKey::ZeroSizedImage, vec![]));
        }
        let row = (self.width as usize).checked_mul(self.channels as usize).ok_or_else(
            || key_diags(span, MessageKey::PixelDimensionsTooLarge, vec![]),
        )?;
        let expected = self
            .width
            .checked_mul(self.height)
            .and_then(|size| size.checked_mul(self.channels))
            .ok_or_else(|| {
                key_diags(span, MessageKey::PixelDimensionsTooLarge, vec![])
            })?;
        if expected as usize != data.len() {
            return Err(key_diags(span, MessageKey::PixelDataMismatch, vec![]));
        }
        let mut scanlines = Vec::with_capacity(data.len() + self.height as usize);
        for line in data.chunks(row) {
            scanlines.push(0);
            scanlines.extend_from_slice(line);
        }
        let mut zlib = vec![0x78, 0x01];
        let blocks = scanlines.chunks(65535).collect::<Vec<_>>();
        for (index, block) in blocks.iter().enumerate() {
            let len = block.len() as u16;
            zlib.push(u8::from(index + 1 == blocks.len()));
            zlib.extend_from_slice(&len.to_le_bytes());
            zlib.extend_from_slice(&(!len).to_le_bytes());
            zlib.extend_from_slice(block);
        }
        let (mut a, mut b) = (1u32, 0u32);
        for byte in &scanlines {
            a = (a + u32::from(*byte)) % 65521;
            b = (b + a) % 65521;
        }
        zlib.extend_from_slice(&((b << 16) | a).to_be_bytes());
        let mut header = Vec::with_capacity(13);
        header.extend_from_slice(&self.width.to_be_bytes());
        header.extend_from_slice(&self.height.to_be_bytes());
        header.extend_from_slice(&[8, self.color_type, 0, 0, 0]);
        let mut png = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
        for (kind, body) in
            [(b"IHDR", header.as_slice()), (b"IDAT", &zlib), (b"IEND", &[])]
        {
            png.extend_from_slice(&(body.len() as u32).to_be_bytes());
            let start = png.len();
            png.extend_from_slice(kind);
            png.extend_from_slice(body);
            let mut crc = 0xFFFF_FFFFu32;
            for byte in &png[start..] {
                crc ^= u32::from(*byte);
                for _ in 0..8 {
                    crc = if crc & 1 == 1 { (crc >> 1) ^ 0xEDB8_8320 } else { crc >> 1 };
                }
            }
            png.extend_from_slice(&(!crc).to_be_bytes());
        }
        Ok(png)
    }
}

/// `image(source, width?, height?)` → `Content::Image`.
///
/// Path/Str is loaded through the injected World; recognized raster bytes stay
/// in RAM without file access. The original source is retained independently
/// of the payload. Layout resolves intrinsic and explicit dimensions through
/// its ImageSizer port.
pub fn native_image(
    _ctx: &mut EvalContext,
    args: &Args,
    world: &dyn crate::contracts::world::World,
    current_file: FileId,
) -> SourceResult<Value> {
    // P1481: aceita também alt como descrição semântica.
    for key in args.named.keys() {
        if !matches!(
            key.as_str(),
            "width" | "height" | "fit" | "page" | "alt" | "format" | "scaling"
        ) {
            return Err(unexpected_named_diags(args.span, key));
        }
    }

    // P835 (#20) — `page:` aceite como no-op validado (decisão do dono,
    // 2026-07-22). No vanilla o parâmetro só tem efeito para fontes PDF
    // (`visualize/image/mod.rs:158-161`) — e PDF-como-fonte continua
    // scope-out (P781/DEBT-68) — mas o cast é validado em qualquer fonte:
    // `page: 0` → `number must be positive`; outro tipo →
    // `expected integer, found {tipo}` (mensagens verbatim medidas em P835).
    if let Some(v) = args.named.get("page") {
        match v {
            Value::Int(i) if *i > 0 => {} // aceite, sem efeito até DEBT-68 reabrir
            Value::Int(_) => {
                return Err(key_diags(
                    args.span,
                    MessageKey::NumberMustBePositive,
                    vec![],
                ));
            }
            other => {
                return Err(found_diags(args.span, &["integer"], other));
            }
        }
    }

    let source_value = match args.items.first() {
        Some(value @ (Value::Str(_) | Value::Path(_) | Value::Bytes(_))) => value,
        Some(other) => {
            return Err(found_diags(args.span, &["path", "string", "bytes"], other));
        }
        None => {
            return Err(missing_arg_diags(args.span, "source"));
        }
    };

    let requested = requested_image_format(args)?;
    validate_image_scaling(args)?;

    let (path, data, origin) = if let Value::Bytes(bytes) = source_value {
        match detect_image_format(bytes.as_slice()) {
            ImageFormat::Unknown if matches!(requested, RequestedFormat::Auto) => {
                return Err(key_diags(args.span, MessageKey::UnknownImageFormat, vec![]));
            }
            ImageFormat::Jpeg
            | ImageFormat::Png
            | ImageFormat::Gif
            | ImageFormat::WebP
            | ImageFormat::Svg
            | ImageFormat::Unknown => (
                None,
                std::sync::Arc::new(bytes.as_slice().to_vec()),
                crate::entities::svg_image::SvgOrigin::Inline(current_file),
            ),
        }
    } else {
        let (rooted, data) = match crate::compiler::stdlib::read_path_value(
            source_value,
            world,
            current_file,
        ) {
            Ok(pair) => pair,
            Err(mut diagnostics) => {
                for diagnostic in &mut diagnostics {
                    diagnostic.span = args.span;
                }
                return Err(diagnostics);
            }
        };
        (
            Some(rooted.vpath().get_with_slash().to_string()),
            data,
            crate::entities::svg_image::SvgOrigin::File(rooted),
        )
    };

    // P772p — antes: formato não reconhecido/corrompido era omitido em
    // silêncio na exportação PDF (L3, `eprintln!`), sem erro de compilação
    // (P650 item 2, P772k). Validação de assinatura movida para aqui
    // (avaliação, L1) — paridade textual com o vanilla para o caso
    // "unknown image format" (`typst_library::visualize::image::mod.rs:344`).
    // Não decodifica a imagem inteira (pureza de L1) — só a assinatura;
    // corrupção mais funda que a assinatura é apanhada em L3 por
    // `validate_document_images` no pipeline (P833/#18 — erro de compilação
    // no formato do vanilla), e GIF/WebP são aceites desde P833/#17.
    let lower_path = path.as_ref().map(|path| path.to_lowercase());
    let (format, data) = match requested {
        RequestedFormat::Pixel(pixmap) => {
            (ImageFormat::Png, std::sync::Arc::new(pixmap.encode_png(&data, args.span)?))
        }
        RequestedFormat::Pdf => {
            return Err(key_diags(args.span, MessageKey::PdfImagesUnsupported, vec![]));
        }
        RequestedFormat::Fixed(format) => (format, data),
        RequestedFormat::Auto => (
            match path.as_deref().and_then(|p| p.rsplit('.').next()) {
                Some("svg" | "svgz") => ImageFormat::Svg,
                Some("png") => ImageFormat::Png,
                Some("jpg" | "jpeg") => ImageFormat::Jpeg,
                Some("gif") => ImageFormat::Gif,
                Some("webp") => ImageFormat::WebP,
                _ => detect_image_format(&data),
            },
            data,
        ),
    };
    if format != ImageFormat::Svg && detect_image_format(&data) == ImageFormat::Svg {
        return Err(key_diags(args.span, MessageKey::ImageFormatMismatch, vec![]));
    }
    let svg = (format == ImageFormat::Svg)
        .then_some(crate::entities::svg_image::SvgSource { origin, span: args.span });
    // P781 — vanilla SUPORTA `#image("ficheiro.pdf")` (embute uma página do
    // PDF fonte via `hayro`/`hayro-syntax` + `krilla::draw_pdf_page` como
    // Form XObject). Cristalino não tem motor de renderização/parsing PDF
    // nem write vetorial de Form XObject no exportador (hand-rolled, sem
    // krilla) — decisão registada (`paridade-producao-p781.md`): scope-out
    // consciente, dependência pesada (`hayro` pull ~15 crates transitivas,
    // incl. `vello_common`/`vello_cpu`), não implementado. Mensagem
    // dedicada, mesmo padrão de SVG — antes seria "unknown image format"
    // (menos específico, mas já era um erro claro, não omissão silenciosa).
    if lower_path.as_ref().is_some_and(|path| path.ends_with(".pdf")) {
        return Err(key_diags(args.span, MessageKey::PdfImagesUnsupported, vec![]));
    }
    if format == ImageFormat::Unknown
        || (format != ImageFormat::Svg
            && detect_image_format(&data) == ImageFormat::Unknown)
    {
        return Err(key_diags(args.span, MessageKey::UnknownImageFormat, vec![]));
    }

    let width = args.named.get("width").cloned().map(Box::new);
    let height = args.named.get("height").cloned().map(Box::new);

    let fit = args
        .named
        .get("fit")
        .and_then(|v| match v {
            Value::Str(s) => Some(s.clone()),
            _ => None,
        })
        .unwrap_or_else(|| EcoString::from("cover"));

    if !matches!(fit.as_str(), "contain" | "cover" | "stretch") {
        return Err(vec![expected_diag(
            args.span,
            &["\"cover\"", "\"contain\"", "\"stretch\""],
        )]);
    }

    let alt = match args.named.get("alt") {
        Some(Value::Str(value)) => Some(value.clone()),
        Some(other) => {
            return Err(found_diags(args.span, &["string"], other));
        }
        None => None,
    };
    Ok(Value::Content(Content::Image(std::sync::Arc::new(
        crate::entities::elements::image::ImageElem {
            format: Some(format),
            svg,
            path,
            source: Some(source_value.clone()),
            alt,
            data: PtrEqArc(data),
            width,
            height,
            fit,
        },
    ))))
}

/// P1473 (Agente B) — contrato RED de `figure.caption` (escopo reduzido:
/// construção sem síntese). Fonte:
/// `lab/history/construction/records/00_nucleo/materialization/typst-passo-1473.md` +
/// `00_nucleo/prompts/core/compiler/stdlib/figure_image.md` §P1473 +
/// `00_nucleo/prompts/core/entities/elements/figure_caption.md`. Escrito sem ver
/// a implementação (isolamento Agente A/B).
///
/// `Content::FigureCaption`/`FigureCaptionElem` ainda não existem neste
/// baseline — para não depender de um tipo Rust inexistente (o que
/// quebraria a compilação de todo o crate, impedindo confirmar o RED de
/// qualquer outro teste), os observáveis internos (`body`/`position`/
/// `separator`) são verificados por três vias genéricas já existentes e
/// exaustivamente casadas sobre `Content` (logo obrigatoriamente
/// actualizadas quando a variante nova for acrescentada):
/// `Content::elem_name()`, `Content::plain_text()` (delega a `body` por
/// especificação do L0 da entidade) e `format!("{:?}", content)` (Debug
/// derivado da entidade — `position: None`/`Some(..)` como substring).
/// `Content::Figure`/`FigureElem` já existem hoje — usados directamente
/// (sem risco de compilação) para confirmar que `native_figure` extrai o
/// `.body` do `Content::FigureCaption` recebido em `caption:`.
#[cfg(test)]
mod p1473_tests {
    use super::*;
    use crate::compiler::eval::eval_expression;
    use crate::entities::source_result::SourceResult;

    #[derive(Default)]
    struct NullWorld {
        library: crate::entities::world_types::Library,
        book: crate::entities::font_book::FontBook,
    }
    impl crate::contracts::world::World for NullWorld {
        fn library(&self) -> &crate::entities::world_types::Library {
            &self.library
        }
        fn book(&self) -> &crate::entities::font_book::FontBook {
            &self.book
        }
        fn main(&self) -> FileId {
            FileId::from_raw(std::num::NonZeroU16::new(1473).unwrap())
        }
        fn source(
            &self,
            _: FileId,
        ) -> crate::entities::world_types::FileResult<crate::entities::source::Source>
        {
            Err(crate::entities::world_types::FileError::NotFound(Default::default()))
        }
        fn file(
            &self,
            _: FileId,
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

    fn eval(src: &str) -> SourceResult<Value> {
        eval_expression(&NullWorld::default(), src).0
    }

    fn expect_ok(src: &str) -> Value {
        match eval(src) {
            Ok(v) => v,
            Err(errors) => panic!("{src}: esperava Ok, obteve Err({errors:?})"),
        }
    }

    fn expect_err_message(src: &str) -> String {
        match eval(src) {
            Err(errors) => {
                assert_eq!(
                    errors.len(),
                    1,
                    "{src}: esperava exactamente 1 diagnóstico, obteve {errors:?}"
                );
                crate::entities::source_result::described(&errors[0])
            }
            Ok(v) => panic!("{src}: esperava Err, obteve Ok({v:?})"),
        }
    }

    #[test]
    fn figure_accepts_alt_text() {
        assert!(matches!(
            expect_ok("figure(rect(), alt: \"A red rectangle\")"),
            Value::Content(_)
        ));
        assert!(matches!(expect_ok("figure(rect(), alt: none)"), Value::Content(_)));
        assert!(eval("figure(rect(), alt: 1)").is_err());
    }

    fn content_plain_text(src: &str) -> String {
        match expect_ok(src) {
            Value::Content(c) => c.plain_text(),
            other => panic!("{src}: esperava Value::Content, obteve {other:?}"),
        }
    }

    #[test]
    fn p1473_figure_caption_type_is_function() {
        assert_eq!(expect_ok("type(figure.caption) == function"), Value::Bool(true));
    }

    #[test]
    fn p1473_figure_caption_constructs_body_only() {
        let value = expect_ok("figure.caption([hello])");
        let Value::Content(content) = &value else {
            panic!("esperava Value::Content, obteve {value:?}");
        };
        assert_eq!(content.elem_name(), "figure.caption");
        assert_eq!(content.plain_text(), content_plain_text("[hello]"));
        let debug = format!("{content:?}");
        assert!(
            debug.contains("position: None"),
            "position deve ficar None quando não fornecido: {debug}"
        );
        assert!(
            debug.contains("separator: None"),
            "separator deve ficar None quando não fornecido: {debug}"
        );
    }

    #[test]
    fn p1473_figure_caption_constructs_with_position_and_separator() {
        let value = expect_ok("figure.caption([hello], position: top, separator: [--])");
        let Value::Content(content) = &value else {
            panic!("esperava Value::Content, obteve {value:?}");
        };
        let debug = format!("{content:?}");
        assert!(
            debug.contains("position: Some("),
            "position deve ficar Some quando fornecido: {debug}"
        );
        assert!(
            debug.contains("separator: Some("),
            "separator deve ficar Some quando fornecido: {debug}"
        );
    }

    #[test]
    fn p1473_native_figure_accepts_figure_caption_and_extracts_body() {
        let expected_body = match eval("[x]") {
            Ok(Value::Content(c)) => c,
            other => panic!("[x]: esperava Ok(Value::Content), obteve {other:?}"),
        };
        let value = expect_ok("figure(rect(), caption: figure.caption([x]))");
        match value {
            // `Content::Figure`/`FigureElem` já existem hoje — nenhum risco
            // de compilação em referenciá-los directamente.
            Value::Content(Content::Figure(fe)) => {
                assert_eq!(
                    fe.caption,
                    Some(expected_body),
                    "native_figure deve extrair o `.body` do FigureCaption, \
                     não preservar o wrapper inteiro"
                );
            }
            other => panic!("esperava Content::Figure, obteve {other:?}"),
        }
    }

    #[test]
    fn p1473_figure_caption_missing_body() {
        assert_eq!(expect_err_message("figure.caption()"), "MissingArgument(body)");
    }

    #[test]
    fn p1473_figure_caption_wrong_type() {
        assert_eq!(
            expect_err_message("figure.caption(1)"),
            "ExpectedFound(content, integer)"
        );
    }

    #[test]
    fn p1473_figure_caption_invalid_position() {
        assert_eq!(
            expect_err_message("figure.caption([x], position: left)"),
            "ExpectedTopBottomFound(left)"
        );
    }

    #[test]
    fn p1473_figure_caption_position_wrong_type() {
        assert_eq!(
            expect_err_message(r#"figure.caption([x], position: "top")"#),
            "ExpectedFound(alignment, string)"
        );
    }

    #[test]
    fn p1473_figure_parent_keeps_function_kind_and_direct_call() {
        assert_eq!(expect_ok("type(figure) == function"), Value::Bool(true));
        // Chamada directa (sem caption qualificada) não deve regredir.
        eval(r#"figure(rect(), caption: [plain caption])"#)
            .unwrap_or_else(|e| panic!("chamada directa de figure() regrediu: {e:?}"));
    }
    #[test]
    fn figure_domain_rejects_invalid_body_instead_of_empty_content() {
        for (expr, kind) in
            [("1", "integer"), ("true", "boolean"), ("(1,2)", "array"), ("auto", "auto")]
        {
            assert_eq!(
                expect_err_message(&format!("figure({expr})")),
                format!("ExpectedFound(content, {kind})")
            );
        }
        assert_eq!(expect_err_message("figure()"), "MissingArgument(body)");
    }

    #[test]
    fn figure_domain_rejects_invalid_caption_instead_of_type_text() {
        for (expr, kind) in [("1", "integer"), ("true", "boolean"), ("auto", "auto")] {
            assert_eq!(
                expect_err_message(&format!("figure([A],caption:{expr})")),
                format!("ExpectedFound(content|none, {kind})")
            );
        }
    }

    #[test]
    fn figure_domain_rejects_invalid_kind_and_non_element_functions() {
        for (expr, kind) in [
            ("none", "none"),
            ("1", "integer"),
            ("true", "boolean"),
            ("(a:1)", "dictionary"),
            ("[A]", "content"),
        ] {
            assert_eq!(
                expect_err_message(&format!("figure([A],kind:{expr})")),
                format!("ExpectedFound(function|string|auto, {kind})")
            );
        }
        for expr in ["assert", "x=>x", "int", "table.with(columns:1)"] {
            assert_eq!(
                expect_err_message(&format!("figure([A],kind:{expr})")),
                "ExpectedElement"
            );
        }
        for (expr, name) in [
            ("bool", "boolean"),
            ("type(ltr)", "direction"),
            ("type(50%+1pt)", "relative length"),
        ] {
            assert_eq!(
                expect_err_message(&format!("figure([A],kind:{expr})")),
                format!("TypeHasNoConstructor({name})")
            );
        }
        let world = NullWorld::default();
        let mut args = Args::positional(vec![Value::Content(Content::text("A"))]);
        args.named.insert(
            "kind".into(),
            Value::Func(crate::entities::func::Func::native(
                "table",
                crate::compiler::stdlib::native_assert,
            )),
        );
        let errors = native_figure(
            &mut EvalContext::new(),
            &args,
            &world,
            crate::contracts::world::World::main(&world),
        )
        .unwrap_err();
        assert_eq!(
            crate::entities::source_result::described(&errors[0]),
            "ExpectedElement",
            "names must not impersonate element identity"
        );
    }

    #[test]
    fn figure_domain_errors_follow_field_order_and_causal_value_spans() {
        use crate::entities::args::ArgOccurrence;
        let world = NullWorld::default();
        let file = crate::contracts::world::World::main(&world);
        let span = |n| Span::from_range(file, n..n + 1);
        let make = |body, caption| {
            Args::from_occurrences(
                span(1),
                vec![
                    ArgOccurrence {
                        name: None,
                        value: body,
                        span: span(2),
                        value_span: span(3),
                    },
                    ArgOccurrence {
                        name: Some("kind".into()),
                        value: Value::Int(1),
                        span: span(4),
                        value_span: span(5),
                    },
                    ArgOccurrence {
                        name: Some("caption".into()),
                        value: caption,
                        span: span(6),
                        value_span: span(7),
                    },
                ],
            )
        };
        for (body, caption, message, anchor) in [
            (Value::Int(1), Value::Int(1), "ExpectedFound(content, integer)", span(3)),
            (
                Value::Content(Content::text("A")),
                Value::Int(1),
                "ExpectedFound(content|none, integer)",
                span(7),
            ),
            (
                Value::Content(Content::text("A")),
                Value::None,
                "ExpectedFound(function|string|auto, integer)",
                span(5),
            ),
        ] {
            let errors = native_figure(
                &mut EvalContext::new(),
                &make(body, caption),
                &world,
                file,
            )
            .unwrap_err();
            assert_eq!(errors.len(), 1);
            assert_eq!(crate::entities::source_result::described(&errors[0]), message);
            assert_eq!(errors[0].span, anchor);
        }
    }

    #[test]
    fn figure_domain_valid_controls_keep_body_caption_and_explicit_name() {
        for expr in [
            "figure(none)",
            "figure(\"A\")",
            "figure([A],caption:none)",
            "figure([A],caption:\"C\")",
            "figure([A],caption:[C])",
            "figure([A],kind:auto)",
            "{let t=table;figure([A],kind:t)}",
        ] {
            expect_ok(expr);
        }
        let Value::Content(Content::Figure(f)) = expect_ok("figure([A],kind:\"custom\")")
        else {
            panic!("figure expected")
        };
        assert_eq!(
            f.kind,
            Some(Some(crate::entities::elements::figure::FigureKind::Name(
                "custom".into()
            )))
        );
        assert_eq!(f.body.plain_text(), "A");
    }

    #[test]
    fn figure_domain_located_values_are_content_for_body_and_caption() {
        use crate::entities::value::IntrospectedContent;
        let world = NullWorld::default();
        let file = crate::contracts::world::World::main(&world);
        let origin = Span::from_range(file, 21..22);
        let mut locator = crate::entities::locator::Locator::new();
        let body = Value::LocatedContent(
            IntrospectedContent::new(Content::text("A").with_source_span(origin), None),
            locator.next(),
        );
        let caption = Value::LocatedContent(
            IntrospectedContent::new(Content::text("C"), None),
            locator.next(),
        );
        let mut args = Args::positional(vec![body]);
        args.named.insert("caption".into(), caption);
        let Value::Content(Content::Figure(f)) =
            native_figure(&mut EvalContext::new(), &args, &world, file).unwrap()
        else {
            panic!("expected figure")
        };
        assert_eq!(f.body.plain_text(), "A");
        assert_eq!(f.body.source_span(), origin);
        assert_eq!(f.caption.as_ref().unwrap().plain_text(), "C");
    }
    #[test]
    fn figure_symbol_kind_uses_function_cast_diagnostics() {
        for value in ["α", ")"] {
            assert_eq!(
                expect_err_message(&format!("figure([A],kind:symbol(\"{value}\"))")),
                format!("SymbolNotCallable({value})")
            );
        }
        for value in ["^", "(", "[", "⌈", "|", "↔\u{fe0e}", "\u{0302}"] {
            assert_eq!(
                expect_err_message(&format!("figure([A],kind:symbol(\"{value}\"))")),
                "ExpectedElement"
            );
        }
    }

    #[test]
    fn figure_symbol_body_and_caption_keep_effective_grapheme() {
        let Value::Content(Content::Figure(f)) =
            expect_ok("figure(sym.alpha,caption:sym.beta)")
        else {
            panic!("expected figure")
        };
        assert_eq!(f.body.plain_text(), "α");
        assert_eq!(f.caption.as_ref().unwrap().plain_text(), "β");
    }
    #[test]
    fn caption_shape_constructor_uses_content_casts_and_causal_error() {
        for (expr, text) in [("none", ""), ("\"C\"", "C"), ("sym.alpha", "α")] {
            let Value::Content(Content::FigureCaption(c)) =
                expect_ok(&format!("figure.caption({expr})"))
            else {
                panic!("expected caption")
            };
            assert_eq!(c.body.plain_text(), text);
        }
        let Value::Content(Content::FigureCaption(c)) =
            expect_ok("figure.caption([C],separator:none)")
        else {
            panic!("expected caption")
        };
        assert!(c.separator.as_ref().unwrap().is_empty());
        let Value::Content(Content::FigureCaption(c)) =
            expect_ok("figure.caption([C],separator:\"S\")")
        else {
            panic!("expected caption")
        };
        assert_eq!(c.separator.as_ref().unwrap().plain_text(), "S");
        use crate::entities::args::ArgOccurrence;
        let world = NullWorld::default();
        let file = crate::contracts::world::World::main(&world);
        let anchor = Span::from_range(file, 22..23);
        let args = Args::from_occurrences(
            Span::detached(),
            vec![
                ArgOccurrence {
                    name: None,
                    value: Value::Content(Content::text("C")),
                    span: Span::detached(),
                    value_span: Span::detached(),
                },
                ArgOccurrence {
                    name: Some("separator".into()),
                    value: Value::Int(1),
                    span: Span::detached(),
                    value_span: anchor,
                },
            ],
        );
        let errors = native_figure_caption(&mut EvalContext::new(), &args, &world, file)
            .unwrap_err();
        assert_eq!(
            crate::entities::source_result::described(&errors[0]),
            "ExpectedFound(content, integer)"
        );
        assert_eq!(errors[0].span, anchor);
    }

    #[test]
    fn figure_v16_constructor_validates_supplement_before_numbering_and_excess() {
        for expression in [
            "figure([A], numbering: true, supplement: 3)",
            "figure([A], surprise: 9, supplement: 3, numbering: true)",
        ] {
            assert_eq!(
                expect_err_message(expression),
                "ExpectedFound(content|function|none|auto, integer)"
            );
        }
        assert_eq!(
            expect_err_message("figure([A], numbering: true, supplement: none)"),
            "ExpectedFound(string|function|none, boolean)"
        );
        assert_eq!(
            expect_err_message("figure([A], numbering: none, surprise: 9)"),
            "UnexpectedArgument"
        );
    }

    #[test]
    fn figure_v16_constructor_last_supplement_and_numbering_origins_are_causal() {
        use crate::entities::args::ArgOccurrence;
        let world = NullWorld::default();
        let file = crate::contracts::world::World::main(&world);
        for (name, message) in [
            ("supplement", "ExpectedFound(content|function|none|auto, integer)"),
            ("numbering", "ExpectedFound(string|function|none, integer)"),
        ] {
            let anchor = Span::from_range(file, 31..32);
            let args = Args::from_occurrences(
                Span::from_range(file, 1..50),
                vec![
                    ArgOccurrence {
                        name: None,
                        value: Value::Content(Content::text("A")),
                        span: Span::detached(),
                        value_span: Span::detached(),
                    },
                    ArgOccurrence {
                        name: Some(name.into()),
                        value: Value::None,
                        span: Span::detached(),
                        value_span: Span::detached(),
                    },
                    ArgOccurrence {
                        name: Some(name.into()),
                        value: Value::Int(3),
                        span: Span::from_range(file, 25..32),
                        value_span: anchor,
                    },
                ],
            );
            let errors =
                native_figure(&mut EvalContext::new(), &args, &world, file).unwrap_err();
            assert_eq!(errors.len(), 1);
            assert_eq!(crate::entities::source_result::described(&errors[0]), message);
            assert_eq!(errors[0].span, anchor);
            let mut fallback = args.clone();
            fallback.occurrences.as_mut().unwrap().last_mut().unwrap().value_span =
                Span::detached();
            let errors = native_figure(&mut EvalContext::new(), &fallback, &world, file)
                .unwrap_err();
            assert_eq!(errors[0].span, Span::from_range(file, 25..32));
        }
    }
    #[test]
    fn figure_reference_constructor_retains_existing_prepared_supplement_alias() {
        use crate::entities::{
            content::LocatedContent,
            elements::figure::{FigureElem, FigureKind, FigureSupplement},
            func::Func,
            locator::Locator,
            value::IntrospectedContent,
        };
        use std::sync::Arc;
        let world = NullWorld::default();
        let file = crate::contracts::world::World::main(&world);
        let kind = FigureKind::Element(Func::native(
            "table",
            crate::compiler::stdlib::native_table,
        ));
        let inner = Content::Figure(Arc::new(FigureElem {
            placement: None,
            resolved_placement: None,
            body: Content::strong(Content::text("BODY")),
            caption: Some(Content::text("CAPTION")),
            kind: Some(Some(kind.clone())),
            resolved_kind: Some(kind),
            supplement: Some(FigureSupplement::Content(Content::text("LEXICAL"))),
            resolved_supplement: Some(Some(Content::text("RESOLVED"))),
        }));
        let location = Locator::new().next();
        let snapshot = IntrospectedContent::new(inner.clone(), None);
        let mut args = Args::positional(vec![Value::Content(Content::text("OUTER"))]);
        args.named
            .insert("supplement".into(), Value::LocatedContent(snapshot, location));
        let Value::Content(Content::Figure(outer)) =
            native_figure(&mut EvalContext::new(), &args, &world, file).unwrap()
        else {
            panic!("expected outer Figure");
        };
        let Some(FigureSupplement::Content(Content::Located(alias))) = &outer.supplement
        else {
            panic!(
                "an already prepared supplement must retain its actual Located identity"
            );
        };
        let LocatedContent { body, location: retained } = alias.as_ref();
        assert_eq!(*retained, location);
        assert_eq!(body, &inner, "all prepared language fields must survive the cast");
        assert_eq!(
            body.get_field("body").unwrap(),
            Value::Content(Content::strong(Content::text("BODY")))
        );
        assert_eq!(
            body.get_field("supplement").unwrap(),
            Value::Content(Content::text("RESOLVED"))
        );
        assert!(outer.resolved_kind.is_none(), "outer remains lexical construction");
        assert!(outer.resolved_supplement.is_none());
    }
}

#[cfg(test)]
mod layout_feature_parity_tests {
    use super::*;

    fn with(format: Value) -> Args {
        let mut args =
            Args::positional(vec![Value::Bytes(vec![0x10, 0x20, 0x30].into())]);
        args.named.insert("format".into(), format);
        args
    }

    fn pixel(encoding: &str, width: i64, height: i64) -> Value {
        let mut dict = indexmap::IndexMap::with_hasher(rustc_hash::FxBuildHasher);
        dict.insert("encoding".into(), Value::Str(encoding.into()));
        dict.insert("width".into(), Value::Int(width));
        dict.insert("height".into(), Value::Int(height));
        Value::Dict(dict)
    }

    #[test]
    fn raw_pixels_become_a_png_payload() {
        let Ok(RequestedFormat::Pixel(format)) =
            requested_image_format(&with(pixel("rgb8", 1, 1)))
        else {
            panic!("pixel format expected")
        };
        let png = format.encode_png(&[0x10, 0x20, 0x30], Span::detached()).unwrap();
        assert_eq!(detect_image_format(&png), ImageFormat::Png);
        assert_eq!(&png[16..24], &[0, 0, 0, 1, 0, 0, 0, 1]);
        assert_eq!(png[25], 2);
        let error = format.encode_png(&[0x10], Span::detached()).unwrap_err();
        assert_eq!(error[0].described().as_str(), "PixelDataMismatch");
    }

    #[test]
    fn pixel_formats_are_validated() {
        let Ok(RequestedFormat::Pixel(empty)) =
            requested_image_format(&with(pixel("luma8", 0, 0)))
        else {
            panic!("pixel format expected")
        };
        let error = empty.encode_png(&[], Span::detached()).unwrap_err();
        assert_eq!(error[0].described().as_str(), "ZeroSizedImage");
        assert!(requested_image_format(&with(pixel("png", 1, 1))).is_err());
        assert!(matches!(
            requested_image_format(&with(Value::Str("svg".into()))),
            Ok(RequestedFormat::Fixed(ImageFormat::Svg))
        ));
        assert!(requested_image_format(&with(Value::Str("rgba8".into()))).is_err());
    }

    #[test]
    fn scaling_accepts_the_language_values() {
        let mut args = Args::positional(vec![]);
        for value in
            [Value::Auto, Value::Str("smooth".into()), Value::Str("pixelated".into())]
        {
            args.named.insert("scaling".into(), value);
            assert!(validate_image_scaling(&args).is_ok());
        }
        args.named.insert("scaling".into(), Value::Str("blurry".into()));
        assert!(validate_image_scaling(&args).is_err());
    }
}

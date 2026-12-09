//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/shell/cli/serialize.md
//! @prompt-hash 279033d9
//! @layer L2
//! @updated 2026-12-03
//!
//! Serialization of eval and query results: JSON, YAML and Raw (ADR-0109 atomization of `shell/cli.md`).

use typst_core::entities::source_result::{Message, MessageArg, MessageKey, Severity};
use typst_core::entities::value::Value;

use crate::catalog::Locale;

use super::args::{EvalFormat, QueryFormat};
use super::semantic::{eval_type_name, semantic_field, value_to_semantic, SemanticValue};

/// An error the command line reports itself: a keyed message and its hints
/// (ADR-0133). L4 prints it with [`CliError::report`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CliError {
    /// The error line.
    pub message: Message,
    /// The hints, in display order.
    pub hints: Vec<Message>,
    /// Whether the hints print as bare `hint:` lines, as the vanilla does for
    /// `--format=raw`, instead of ` = hint:` notes.
    pub bare_hints: bool,
}

impl CliError {
    fn new(message: Message) -> Self {
        Self { message, hints: Vec::new(), bare_hints: false }
    }

    /// The error as the lines L4 writes to stderr, in `locale`.
    pub fn report(&self, locale: Locale) -> String {
        if !self.bare_hints {
            return crate::diagnostic::format_cli_report(
                Severity::Error,
                &self.message,
                &self.hints,
                locale,
            );
        }
        let mut out = crate::diagnostic::format_cli_report(
            Severity::Error,
            &self.message,
            &[],
            locale,
        );
        for hint in &self.hints {
            out.push_str(&format!(
                "{}: {}\n",
                crate::catalog::render_label(crate::catalog::LabelKey::Hint, &[], locale),
                crate::catalog::render_message(hint, locale)
            ));
        }
        out
    }
}

/// Serializa o resultado público de `typst eval`.
pub fn serialize_eval(
    value: &Value,
    format: EvalFormat,
    pretty: bool,
) -> Result<Vec<u8>, CliError> {
    match format {
        EvalFormat::Raw => match value {
            Value::Str(s) => Ok(s.as_bytes().to_vec()),
            Value::Bytes(b) => Ok(b.as_slice().to_vec()),
            other => Err(CliError {
                message: Message::new(
                    MessageKey::CannotPrintInRawFormat,
                    vec![MessageArg::Type(eval_type_name(other).to_string())],
                ),
                hints: vec![Message::plain(MessageKey::RawFormatOnlyStringsAndBytes)],
                bare_hints: true,
            }),
        },
        EvalFormat::Json => serialize_semantic(&value_to_semantic(value), true, pretty),
        EvalFormat::Yaml => serialize_semantic(&value_to_semantic(value), false, false),
    }
}

/// Serializa resultados do subcomando deprecated `query`.
pub fn serialize_query(
    elements: &[Value],
    field: Option<&str>,
    one: bool,
    pretty: bool,
) -> Result<Vec<u8>, CliError> {
    serialize_query_with_format(elements, field, one, pretty, QueryFormat::Json)
}

/// Serializa query no formato já resolvido pelo parser L2.
pub fn serialize_query_with_format(
    elements: &[Value],
    field: Option<&str>,
    one: bool,
    pretty: bool,
    format: QueryFormat,
) -> Result<Vec<u8>, CliError> {
    let mut values = elements.iter().map(value_to_semantic).collect::<Vec<_>>();
    let output = if one {
        if values.len() != 1 {
            return Err(CliError::new(Message::new(
                MessageKey::ExpectedExactlyOneElement,
                vec![MessageArg::Int(values.len() as i64)],
            )));
        }
        let value = values.remove(0);
        match field {
            Some(field) => semantic_field(&value, field).cloned().ok_or_else(|| {
                CliError::new(Message::plain(MessageKey::NoSuchFieldForElement))
            })?,
            None => value,
        }
    } else {
        if let Some(field) = field {
            values = values
                .into_iter()
                .filter_map(|value| semantic_field(&value, field).cloned())
                .collect();
        }
        SemanticValue::Array(values)
    };
    serialize_semantic(
        &output,
        matches!(format, QueryFormat::Json),
        pretty && matches!(format, QueryFormat::Json),
    )
}

fn serialize_semantic(
    value: &SemanticValue,
    json: bool,
    pretty: bool,
) -> Result<Vec<u8>, CliError> {
    if json {
        let json = SemanticJson(value);
        let mut bytes = if pretty {
            serde_json::to_vec_pretty(&json)
        } else {
            serde_json::to_vec(&json)
        }
        .map_err(|e| {
            CliError::new(Message::new(
                MessageKey::FailedToSerializeResult,
                vec![MessageArg::External(e.to_string())],
            ))
        })?;
        bytes.push(b'\n');
        Ok(bytes)
    } else {
        let mut yaml = String::new();
        write_yaml(value, 0, &mut yaml);
        if !yaml.ends_with('\n') {
            yaml.push('\n');
        }
        Ok(yaml.into_bytes())
    }
}

/// Borrowed JSON view of the immutable semantic projection.
struct SemanticJson<'a>(&'a SemanticValue);

impl serde::Serialize for SemanticJson<'_> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::{SerializeMap, SerializeSeq};

        match self.0 {
            SemanticValue::Null => serializer.serialize_unit(),
            SemanticValue::Bool(value) => serializer.serialize_bool(*value),
            SemanticValue::Int(value) => serializer.serialize_i64(*value),
            SemanticValue::Float(value) if value.is_finite() => {
                serializer.serialize_f64(*value)
            }
            SemanticValue::Float(_) => serializer.serialize_unit(),
            SemanticValue::String(value) => serializer.serialize_str(value),
            SemanticValue::Array(values) => {
                let mut sequence = serializer.serialize_seq(Some(values.len()))?;
                for value in values {
                    sequence.serialize_element(&SemanticJson(value))?;
                }
                sequence.end()
            }
            SemanticValue::Object(fields) => {
                // Borrow the last value for each key, then emit it at the first
                // occurrence to preserve insertion-ordered duplicate replacement.
                let mut last_values =
                    std::collections::HashMap::with_capacity(fields.len());
                for (key, value) in fields {
                    last_values.insert(key.as_str(), value);
                }
                let mut object = serializer.serialize_map(Some(last_values.len()))?;
                for (key, _) in fields {
                    if let Some(value) = last_values.remove(key.as_str()) {
                        object.serialize_entry(key, &SemanticJson(value))?;
                    }
                }
                object.end()
            }
        }
    }
}

#[cfg(test)]
#[path = "semantic_json_tests.rs"]
mod semantic_json_tests;

#[cfg(test)]
pub(super) fn semantic_to_json(value: &SemanticValue) -> serde_json::Value {
    match value {
        SemanticValue::Null => serde_json::Value::Null,
        SemanticValue::Bool(v) => (*v).into(),
        SemanticValue::Int(v) => (*v).into(),
        SemanticValue::Float(v) => serde_json::Number::from_f64(*v)
            .map(serde_json::Value::Number)
            .unwrap_or(serde_json::Value::Null),
        SemanticValue::String(v) => v.as_str().into(),
        SemanticValue::Array(values) => {
            serde_json::Value::Array(values.iter().map(semantic_to_json).collect())
        }
        SemanticValue::Object(fields) => serde_json::Value::Object(
            fields
                .iter()
                .map(|(key, value)| (key.clone(), semantic_to_json(value)))
                .collect(),
        ),
    }
}

fn write_yaml(value: &SemanticValue, indent: usize, out: &mut String) {
    match value {
        SemanticValue::Array(values) if values.is_empty() => out.push_str("[]"),
        SemanticValue::Object(fields) if fields.is_empty() => out.push_str("{}"),
        SemanticValue::Array(values) => {
            for value in values {
                out.push_str(&" ".repeat(indent));
                out.push('-');
                if yaml_is_scalar(value) {
                    out.push(' ');
                    write_yaml_scalar(value, out);
                    out.push('\n');
                } else {
                    out.push('\n');
                    write_yaml(value, indent + 2, out);
                }
            }
        }
        SemanticValue::Object(fields) => {
            for (key, value) in fields {
                out.push_str(&" ".repeat(indent));
                write_yaml_string(key, out);
                out.push(':');
                if yaml_is_scalar(value) {
                    out.push(' ');
                    write_yaml_scalar(value, out);
                    out.push('\n');
                } else {
                    out.push('\n');
                    write_yaml(value, indent + 2, out);
                }
            }
        }
        scalar => write_yaml_scalar(scalar, out),
    }
}

fn yaml_is_scalar(value: &SemanticValue) -> bool {
    !matches!(value, SemanticValue::Array(values) if !values.is_empty())
        && !matches!(value, SemanticValue::Object(fields) if !fields.is_empty())
}

fn write_yaml_scalar(value: &SemanticValue, out: &mut String) {
    match value {
        SemanticValue::Null => out.push_str("null"),
        SemanticValue::Bool(v) => out.push_str(if *v { "true" } else { "false" }),
        SemanticValue::Int(v) => out.push_str(&v.to_string()),
        SemanticValue::Float(v) if v.is_nan() => out.push_str(".nan"),
        SemanticValue::Float(v) if *v == f64::INFINITY => out.push_str(".inf"),
        SemanticValue::Float(v) if *v == f64::NEG_INFINITY => out.push_str("-.inf"),
        SemanticValue::Float(v) => out.push_str(&v.to_string()),
        SemanticValue::String(v) => write_yaml_string(v, out),
        SemanticValue::Array(_) => out.push_str("[]"),
        SemanticValue::Object(_) => out.push_str("{}"),
    }
}

fn write_yaml_string(value: &str, out: &mut String) {
    let reserved = matches!(
        value,
        "null"
            | "Null"
            | "NULL"
            | "true"
            | "True"
            | "TRUE"
            | "false"
            | "False"
            | "FALSE"
            | "~"
    );
    let plain = !value.is_empty()
        && !reserved
        && value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-'))
        && !value.starts_with(|c: char| c.is_ascii_digit() || c == '-');
    if plain {
        out.push_str(value);
    } else {
        out.push_str(&serde_json::to_string(value).expect("string JSON infallible"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::EvalFormat;
    use typst_core::entities::elements::math_attach::MathAttachSlot;

    #[test]
    fn p1137_eval_json_inteiro_tem_newline() {
        assert_eq!(
            serialize_eval(&Value::Int(6), EvalFormat::Json, false).unwrap(),
            b"6\n"
        );
    }

    #[test]
    fn p1137_eval_json_array_e_estrutural() {
        let value = Value::Array(vec![Value::Int(2), Value::Int(3)]);
        assert_eq!(serialize_eval(&value, EvalFormat::Json, false).unwrap(), b"[2,3]\n");
    }

    #[test]
    fn p1137_eval_raw_string_nao_tem_newline() {
        assert_eq!(
            serialize_eval(&Value::from("abc"), EvalFormat::Raw, false).unwrap(),
            b"abc"
        );
    }

    #[test]
    fn p1137_eval_raw_inteiro_falha() {
        let error = serialize_eval(&Value::Int(3), EvalFormat::Raw, false).unwrap_err();
        assert_eq!(
            error.hints,
            vec![Message::plain(MessageKey::RawFormatOnlyStringsAndBytes)]
        );
    }

    #[test]
    fn p1163_eval_json_symbol_serializa_grapheme_integral() {
        use typst_core::entities::symbol::Symbol;

        for grapheme in ["❤️", "👩‍💻", "❣️"] {
            let value = Value::Symbol(Symbol::new(grapheme, "test"));
            let expected = format!("{}\n", serde_json::to_string(grapheme).unwrap());
            assert_eq!(
                serialize_eval(&value, EvalFormat::Json, false).unwrap(),
                expected.as_bytes()
            );
            assert_eq!(
                serialize_eval(&value, EvalFormat::Json, true).unwrap(),
                expected.as_bytes()
            );
        }
    }

    #[test]
    fn p1163_eval_raw_symbol_nomeia_tipo_publico() {
        use typst_core::entities::symbol::Symbol;

        let value = Value::Symbol(Symbol::new("❤️", "heart"));
        let error = serialize_eval(&value, EvalFormat::Raw, false).unwrap_err();
        assert_eq!(
            error.report(Locale::En),
            "error: cannot print symbol in raw format\nhint: `--format=raw` only supports strings and bytes\n"
        );
    }

    #[test]
    fn p1225_eval_json_stroke_e_nominal_e_raw_permanece_proibido() {
        use typst_core::entities::geometry::{
            DashLength, DashPattern, LineCap, LineJoin, Stroke, StrokeFields,
        };
        let value = Value::from(Stroke {
            cap: LineCap::Round,
            join: LineJoin::Bevel,
            dash: Some(DashPattern {
                array: vec![DashLength::Length(2.0), DashLength::LineWidth],
                phase: -0.5,
            }),
            miter_limit: 2.0,
            specified: StrokeFields {
                cap: true,
                join: true,
                dash: true,
                miter_limit: true,
                ..StrokeFields::default()
            },
            ..Stroke::default()
        });
        let json =
            String::from_utf8(serialize_eval(&value, EvalFormat::Json, false).unwrap())
                .unwrap();
        assert!(json.contains("cap: \\\"round\\\""));
        assert!(json.contains("join: \\\"bevel\\\""));
        assert!(json.contains("array: (2pt, \\\"dot\\\")"));
        assert!(json.contains("phase: -0.5pt"));
        assert!(json.contains("miter-limit: 2"));
        assert!(serialize_eval(&value, EvalFormat::Raw, false).is_err());
        assert_eq!(
            serialize_eval(
                &Value::Color(typst_core::entities::layout_types::Color::rgb(0, 0, 0)),
                EvalFormat::Json,
                false,
            )
            .unwrap(),
            b"\"rgb(\\\"#000000\\\")\"\n"
        );
    }

    #[test]
    fn p1137_query_heading_json_vanilla() {
        let heading = typst_core::entities::content::Content::heading(
            1,
            typst_core::entities::content::Content::text("First"),
        );
        let json = String::from_utf8(
            serialize_query(&[Value::Content(heading)], None, false, false).unwrap(),
        )
        .unwrap();
        assert!(json.starts_with("[{\"func\":\"heading\",\"level\":1"));
        assert!(json.contains("\"body\":{\"func\":\"text\",\"text\":\"First\"}"));
    }

    #[test]
    fn p1137_query_field_e_one() {
        let heading = typst_core::entities::content::Content::heading(
            1,
            typst_core::entities::content::Content::text("First"),
        );
        assert_eq!(
            serialize_query(
                &[Value::Content(heading.clone())],
                Some("level"),
                false,
                false
            )
            .unwrap(),
            b"[1]\n"
        );
        let one = serialize_query(&[Value::Content(heading)], None, true, false).unwrap();
        assert!(one.starts_with(b"{\"func\":\"heading\""));
    }

    #[test]
    fn p1460_raw_heading_delega_owner_e_preserva_transcripts() {
        use std::str::FromStr;
        use typst_core::compiler::lang::heading_supplement_for_lang;
        use typst_core::entities::content::Content;
        use typst_core::entities::lang::Lang;

        for (lang, expected) in [
            (None, "Section"),
            (Some("de"), "Abschnitt"),
            (Some("fr"), "Section"),
            (Some("pt"), "Seção"),
            (Some("af"), "Section"),
        ] {
            let parsed = lang.map(|code| Lang::from_str(code).unwrap());
            assert_eq!(heading_supplement_for_lang(parsed.as_ref()), expected);
        }

        let heading = Content::heading(1, Content::text("Probe"));
        let value = Value::Content(heading.clone());
        assert_eq!(
            serialize_eval(&value, EvalFormat::Json, false).unwrap(),
            concat!(
                "{\"func\":\"heading\",\"level\":1,\"depth\":1,\"offset\":0,",
                "\"numbering\":null,\"supplement\":{\"func\":\"text\",",
                "\"text\":\"Section\"},\"outlined\":true,\"bookmarked\":\"auto\",",
                "\"hanging-indent\":\"auto\",\"body\":{\"func\":\"text\",",
                "\"text\":\"Probe\"}}\n"
            )
            .as_bytes()
        );
        assert_eq!(
            serialize_eval(&value, EvalFormat::Json, true).unwrap(),
            concat!(
                "{\n",
                "  \"func\": \"heading\",\n",
                "  \"level\": 1,\n",
                "  \"depth\": 1,\n",
                "  \"offset\": 0,\n",
                "  \"numbering\": null,\n",
                "  \"supplement\": {\n",
                "    \"func\": \"text\",\n",
                "    \"text\": \"Section\"\n",
                "  },\n",
                "  \"outlined\": true,\n",
                "  \"bookmarked\": \"auto\",\n",
                "  \"hanging-indent\": \"auto\",\n",
                "  \"body\": {\n",
                "    \"func\": \"text\",\n",
                "    \"text\": \"Probe\"\n",
                "  }\n",
                "}\n"
            )
            .as_bytes()
        );
        let yaml = concat!(
            "func: heading\n",
            "level: 1\n",
            "depth: 1\n",
            "offset: 0\n",
            "numbering: null\n",
            "supplement:\n",
            "  func: text\n",
            "  text: Section\n",
            "outlined: true\n",
            "bookmarked: auto\n",
            "hanging-indent: auto\n",
            "body:\n",
            "  func: text\n",
            "  text: Probe\n"
        )
        .as_bytes();
        assert_eq!(serialize_eval(&value, EvalFormat::Yaml, false).unwrap(), yaml);
        assert_eq!(serialize_eval(&value, EvalFormat::Yaml, true).unwrap(), yaml);
        assert_eq!(
            serialize_eval(&value, EvalFormat::Raw, false).unwrap_err().report(Locale::En),
            "error: cannot print content in raw format\nhint: `--format=raw` only supports strings and bytes\n"
        );
        assert_eq!(
            serialize_query(&[Value::Content(heading)], Some("supplement"), true, false)
                .unwrap(),
            b"{\"func\":\"text\",\"text\":\"Section\"}\n"
        );
    }

    #[test]
    fn p1460_snapshot_causal_continua_autoritativo() {
        use typst_core::entities::content::Content;
        use typst_core::entities::locator::Locator;
        use typst_core::entities::value::IntrospectedContent;

        let heading = Content::heading(1, Content::text("Probe"));
        let mut locator = Locator::new();
        let located = Value::LocatedContent(
            IntrospectedContent::new(
                heading,
                Some(
                    std::iter::once((
                        "supplement".into(),
                        Value::Content(Content::text("Abschnitt")),
                    ))
                    .collect(),
                ),
            ),
            locator.next(),
        );

        assert_eq!(
            serialize_query(&[located], Some("supplement"), true, false).unwrap(),
            b"{\"func\":\"text\",\"text\":\"Abschnitt\"}\n"
        );
    }

    fn p1285_metadata_value() -> Value {
        let mut value = Value::Dict(Default::default());
        let Value::Dict(fields) = &mut value else {
            unreachable!();
        };
        fields.insert("name".into(), Value::from("x"));
        fields.insert("n".into(), Value::Int(2));
        value
    }

    #[test]
    fn p1285_eval_version_e_fallbacks_preservam_repr_publica() {
        use std::sync::Arc;
        use typst_core::entities::color::Color;
        use typst_core::entities::func::Func;
        use typst_core::entities::gradient::{Gradient, GradientStop};
        use typst_core::entities::layout_types::{Angle, Length, Pt, Size};
        use typst_core::entities::tiling::{Tiling, TilingBody};
        use typst_core::entities::version::Version;

        let version = Value::from(Version::new(0, 15, 1));
        assert_eq!(
            serialize_eval(&version, EvalFormat::Json, false).unwrap(),
            b"\"version(0, 15, 1)\"\n"
        );

        let fallbacks =
            Value::Array(vec![Value::Auto, Value::Length(Length::pt(12.0)), version]);
        assert_eq!(
            serialize_eval(&fallbacks, EvalFormat::Json, false).unwrap(),
            b"[\"auto\",\"12pt\",\"version(0, 15, 1)\"]\n"
        );

        let gcd = Value::Func(Func::native("calc.gcd", |_ctx, _args, _world, _cf| {
            Ok(Value::None)
        }));
        assert_eq!(serialize_eval(&gcd, EvalFormat::Json, false).unwrap(), b"\"gcd\"\n");

        let gradient = Value::Gradient(Gradient::linear(
            vec![
                GradientStop::unspaced(Color::rgb(255, 65, 54)),
                GradientStop::unspaced(Color::rgb(0, 116, 217)),
            ],
            Angle::deg(180.0),
        ));
        assert_eq!(
            serialize_eval(&gradient, EvalFormat::Json, false).unwrap(),
            b"\"gradient.linear(dir: rtl, (oklab(65.95%, 0.2, 0.108), 0%), (oklab(56.22%, -0.05, -0.17), 100%))\"\n"
        );

        let mut tiling = Tiling::new(TilingBody::Color(Color::rgb(255, 0, 0)));
        tiling.size = Some(Size { width: Pt(10.0), height: Pt(10.0) });
        assert_eq!(
            serialize_eval(&Value::Tiling(Arc::new(tiling)), EvalFormat::Json, false,)
                .unwrap(),
            b"\"tiling((10pt, 10pt), ..)\"\n"
        );
    }

    #[test]
    fn p1285_eval_content_sequence_e_strong_sao_estruturais() {
        use typst_core::entities::content::Content;

        let content = Content::sequence(vec![
            Content::strong(Content::text("Hi")),
            Content::Space,
            Content::text("there"),
        ]);
        assert_eq!(
            serialize_eval(&Value::Content(content), EvalFormat::Json, false).unwrap(),
            br#"{"func":"sequence","children":[{"func":"strong","body":{"func":"text","text":"Hi"}},{"func":"space"},{"func":"text","text":"there"}]}"#
                .iter()
                .copied()
                .chain(std::iter::once(b'\n'))
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn p1285_query_metadata_figure_e_label_preservam_morfologia() {
        use typst_core::entities::color::Color;
        use typst_core::entities::content::Content;
        use typst_core::entities::geometry::ShapeKind;
        use typst_core::entities::layout_types::Length;
        use typst_core::entities::paint::Paint;

        let metadata = Content::metadata(p1285_metadata_value());
        let metadata_json =
            serialize_query(&[Value::Content(metadata)], None, false, false).unwrap();
        let metadata_tree: serde_json::Value =
            serde_json::from_slice(&metadata_json).unwrap();
        assert_eq!(metadata_tree[0]["func"], "metadata");
        assert_eq!(metadata_tree[0]["value"], serde_json::json!({"name": "x", "n": 2}));

        let figure = Content::label(
            "fig-one",
            Content::figure(Content::text("one"), None, None, None),
        );
        let figure_json =
            serialize_query(&[Value::Content(figure)], None, false, false).unwrap();
        let figure_tree: serde_json::Value =
            serde_json::from_slice(&figure_json).unwrap();
        assert_eq!(figure_tree.as_array().unwrap().len(), 1);
        assert_eq!(figure_tree[0]["func"], "figure");
        assert_eq!(figure_tree[0]["label"], "<fig-one>");
        assert_eq!(figure_tree[0]["body"]["func"], "text");
        assert_ne!(figure_tree[0]["func"], "label");

        let rect = Content::shape(
            ShapeKind::Rect,
            Some(Box::new(Value::Length(Length::pt(10.0)))),
            Some(Box::new(Value::Length(Length::pt(20.0)))),
            Some(Paint::solid(Color::rgb(255, 0, 0))),
            None,
        );
        let figure = Content::label(
            "fig",
            Content::Figure(std::sync::Arc::new(
                typst_core::entities::elements::figure::FigureElem {
                    placement: None,
                    resolved_placement: None,
                    body: rect,
                    caption: Some(Content::text("Cap")),
                    kind: Some(Some(
                        typst_core::entities::elements::figure::FigureKind::Element(
                            typst_core::entities::func::Func::native(
                                "image",
                                typst_core::compiler::stdlib::native_image,
                            ),
                        ),
                    )),
                    resolved_kind: Some(
                        typst_core::entities::elements::figure::FigureKind::Element(
                            typst_core::entities::func::Func::native(
                                "image",
                                typst_core::compiler::stdlib::native_image,
                            ),
                        ),
                    ),
                    supplement: None,
                    resolved_supplement: Some(Some(Content::text("Figure"))),
                },
            )),
        );
        let equation = Content::equation(
            Content::math_attach(
                Content::MathIdent("x".into()),
                MathAttachSlot::Present(Content::MathText("2".into())),
                MathAttachSlot::Omitted,
                MathAttachSlot::Omitted,
                MathAttachSlot::Omitted,
                MathAttachSlot::Omitted,
                MathAttachSlot::Omitted,
            ),
            false,
        );
        let tree: serde_json::Value = serde_json::from_slice(
            &serialize_query(
                &[Value::Content(figure), Value::Content(equation)],
                None,
                false,
                false,
            )
            .unwrap(),
        )
        .unwrap();
        assert_eq!(
            tree,
            serde_json::json!([
                {
                    "func": "figure",
                    "body": {
                        "func": "rect",
                        "width": "0% + 10pt",
                        "height": "0% + 20pt",
                        "fill": "rgb(\"#ff0000\")"
                    },
                    "alt": null,
                    "placement": null,
                    "scope": "column",
                    "caption": {
                        "func": "caption",
                        "separator": {"func": "text", "text": ": "},
                        "body": {"func": "text", "text": "Cap"},
                        "kind": "image",
                        "supplement": {"func": "text", "text": "Figure"},
                        "numbering": "1",
                        "counter": "counter(figure.where(kind: image))"
                    },
                    "kind": "image",
                    "supplement": {"func": "text", "text": "Figure"},
                    "numbering": "1",
                    "gap": "0.65em",
                    "outlined": true,
                    "counter": "counter(figure.where(kind: image))",
                    "label": "<fig>"
                },
                {
                    "func": "equation",
                    "block": false,
                    "numbering": null,
                    "number-align": "end + horizon",
                    "supplement": {"func": "text", "text": "Equation"},
                    "alt": null,
                    "body": {
                        "func": "attach",
                        "base": {"func": "symbol", "text": "x"},
                        "t": {"func": "text", "text": "2"}
                    }
                }
            ])
        );
    }

    #[test]
    fn p1285_query_field_e_one_seguem_ordem_e_fallbacks() {
        use typst_core::entities::content::Content;

        let metadata = Content::metadata(p1285_metadata_value());
        assert_eq!(
            serialize_query(&[Value::Content(metadata)], Some("value"), true, false)
                .unwrap(),
            b"{\"name\":\"x\",\"n\":2}\n"
        );

        let figure = Content::figure(Content::text("one"), None, None, None);
        assert_eq!(
            serialize_query(
                &[Value::Content(figure.clone())],
                Some("does-not-exist"),
                false,
                false
            )
            .unwrap(),
            b"[]\n"
        );
        assert_eq!(
            serialize_query(
                &[Value::Content(figure)],
                Some("does-not-exist"),
                true,
                false
            )
            .unwrap_err()
            .report(Locale::En),
            "error: no such field found for element\n"
        );
        assert_eq!(
            serialize_query(&[], None, true, false)
                .unwrap_err()
                .report(Locale::En),
            "error: expected exactly one element, found 0\n"
        );
    }
}

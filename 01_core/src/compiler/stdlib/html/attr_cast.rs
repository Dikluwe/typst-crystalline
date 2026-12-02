//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/html/attr_cast.md
//! @prompt-hash e392a50f
//! @layer L1
//! @updated 2026-09-30

use super::*;

pub(super) fn cast_attr(
    kind: AttrKind,
    value: &Value,
    span: Span,
) -> SourceResult<Option<EcoString>> {
    let string = match kind {
        AttrKind::Str => require_str(value, span)?.into(),
        AttrKind::Int => match value {
            Value::Int(value) => value.to_string().into(),
            other => return type_error(span, &["integer"], other),
        },
        AttrKind::PositiveInt => match value {
            Value::Int(value) if *value > 0 => value.to_string().into(),
            Value::Int(_) => {
                return Err(vec![key_diag(span, MessageKey::NumberMustBePositive, vec![])])
            }
            other => return type_error(span, &["integer"], other),
        },
        AttrKind::NonNegativeInt => match value {
            Value::Int(value) if *value >= 0 => value.to_string().into(),
            Value::Int(_) => {
                return Err(vec![key_diag(
                    span,
                    MessageKey::NumberMustBeAtLeastZero,
                    vec![],
                )])
            }
            other => return type_error(span, &["integer"], other),
        },
        AttrKind::Float => match value {
            Value::Float(value) => value.to_string().into(),
            Value::Int(value) => value.to_string().into(),
            other => return type_error(span, &["float"], other),
        },
        AttrKind::TrueFalse => bool_string(value, span, "true", "false")?.into(),
        AttrKind::Presence => match value {
            Value::Bool(true) => "".into(),
            Value::Bool(false) => return Ok(None),
            other => return type_error(span, &["boolean"], other),
        },
        AttrKind::ListStr => cast_list(value, span, None, false)?.into(),
        AttrKind::ListChar => cast_list(value, span, None, true)?.into(),
        AttrKind::Enum(values) => require_enum(value, span, values)?.into(),
        AttrKind::EnumList(values) => cast_list(value, span, Some(values), false)?.into(),
        AttrKind::EnumOrStr(values) => match value {
            Value::Str(value) => value.clone(),
            other => {
                let mut accepted = quoted(values);
                accepted.push("string".into());
                return Err(vec![found_quoted_diag(span, accepted, other)]);
            }
        },
        AttrKind::NoneEmptyOrEnum(values) => match value {
            Value::None => "".into(),
            Value::Str(value) if values.contains(&value.as_str()) => value.clone(),
            Value::Str(_) => {
                return Err(vec![expected_none_or_enum_diag(span, values)])
            }
            other => {
                let mut accepted = quoted(values);
                accepted.push("none".into());
                return Err(vec![found_quoted_diag(span, accepted, other)])
            }
        },
        AttrKind::BoolOr(values) => match value {
            Value::Bool(value) => value.to_string().into(),
            _ => require_enum(value, span, values)?.into(),
        },
        AttrKind::BoolOrUndefined => match value {
            Value::Bool(value) => value.to_string().into(),
            Value::None => "undefined".into(),
            other => return type_error(
                    span,
                    &["boolean", "none"],
                    other),
        },
        AttrKind::NoneOrEnum(values) => match value {
            Value::None => "none".into(),
            _ => require_enum(value, span, values)?.into(),
        },
        AttrKind::OnOffOrNoneOrEnum(values) => match value {
            Value::Bool(value) => if *value { "on" } else { "off" }.into(),
            Value::None => "none".into(),
            Value::Int(..)
            | Value::Float(..)
            | Value::Str(..)
            | Value::Array(..)
            | Value::Dict(..)
            | Value::Module(..)
            | Value::Datetime(..)
            | Value::Func(..)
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
            | Value::SpotColorant(..) => require_enum(value, span, values)?.into(),
        },
        AttrKind::OnOff => bool_string(value, span, "on", "off")?.into(),
        AttrKind::ContentEditable => match value {
            Value::Bool(value) => value.to_string().into(),
            _ => require_enum(value, span, &["plaintext-only"])?.into(),
        },
        AttrKind::Direction => match value {
            Value::Dir(Dir::LTR) => "ltr".into(),
            Value::Dir(Dir::RTL) => "rtl".into(),
            Value::Auto => "auto".into(),
            other => return type_error(
                    span,
                    &["ltr", "rtl", "auto"],
                    other),
        },
        AttrKind::PresenceOr(values) => match value {
            Value::Bool(true) => "".into(),
            Value::Bool(false) => return Ok(None),
            Value::None
            | Value::Int(..)
            | Value::Float(..)
            | Value::Str(..)
            | Value::Array(..)
            | Value::Dict(..)
            | Value::Module(..)
            | Value::Datetime(..)
            | Value::Func(..)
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
            | Value::SpotColorant(..) => require_enum(value, span, values)?.into(),
        },
        AttrKind::NoneOrStr => match value {
            Value::None => "".into(),
            _ => require_str(value, span)?.into(),
        },
        AttrKind::AutoOr(values) => match value {
            Value::Auto => "auto".into(),
            _ => require_enum(value, span, values)?.into(),
        },
        AttrKind::Preload => match value {
            Value::None => "none".into(),
            Value::Auto => "auto".into(),
            Value::Str(value) if value == "metadata" => value.clone(),
            Value::Str(_) => {
                return Err(vec![preload_diag(span)])
            }
            other => {
                return Err(vec![found_quoted_diag(span, preload_accepted(), other)])
            }
        },
        AttrKind::NoneOrRole => match value {
            Value::None => "none".into(),
            _ => require_enum(value, span, ROLES)?.into(),
        },
        AttrKind::YesNo => bool_string(value, span, "yes", "no")?.into(),
        AttrKind::Datetime => cast_datetime(value, span)?,
        AttrKind::DurationOrDatetime => match value {
            Value::Duration(value) => cast_duration(*value)?.into(),
            Value::Datetime(_) => cast_datetime(value, span)?,
            other => return type_error(
                    span,
                    &["duration", "datetime"],
                    other),
        },
        AttrKind::Color => match value {
            Value::Color(value) => value.clone().to_hex().into(),
            other => return type_error(span, &["color"], other),
        },
        AttrKind::FloatListComma => cast_float_list(value, span, false)?.into(),
        AttrKind::StrListComma => cast_string_list(value, span, ",", true)?.into(),
        AttrKind::StrFloatDatetime => match value {
            Value::Str(value) => value.clone(),
            Value::Float(value) => value.to_string().into(),
            Value::Int(value) => value.to_string().into(),
            Value::Datetime(_) => cast_datetime(value, span)?,
            other => return type_error(
                    span,
                    &["string", "float", "datetime"],
                    other),
        },
        AttrKind::PositiveFloatOr(values) => match value {
            Value::Float(_) | Value::Int(_) => {
                cast_positive_float(value, span)?.to_string().into()
            }
            _ => require_enum(value, span, values)?.into(),
        },
        AttrKind::InputValue => match value {
            Value::Str(value) => value.clone(),
            Value::Float(value) => value.to_string().into(),
            Value::Int(value) => value.to_string().into(),
            Value::Datetime(_) => cast_datetime(value, span)?,
            Value::Color(value) => value.clone().to_hex().into(),
            Value::Array(_) => cast_string_list(value, span, ",", false)?.into(),
            other => {
                return type_error(
                    span,
                    &["string", "float", "datetime", "color", "array"],
                    other,
                )
            }
        },
        AttrKind::SourceSizeList => {
            cast_complex_list(value, span, cast_source_size, ",")?.into()
        }
        AttrKind::ImageCandidateList => {
            cast_complex_list(value, span, cast_image_candidate, ",")?.into()
        }
        AttrKind::IconSizeList => {
            cast_complex_list(value, span, cast_icon_size, " ")?.into()
        }
    };
    Ok(Some(string))
}

/// The values `preload` accepts.
fn preload_accepted() -> Vec<String> {
    vec!["none".into(), "auto".into(), "\"metadata\"".into()]
}

/// ``expected none, auto, or "metadata"``.
fn preload_diag(span: Span) -> SourceDiagnostic {
    key_diag(span, MessageKey::Expected, vec![MessageArg::Types(preload_accepted())])
}

#[cfg(test)]
mod batch_f_tests {
    use super::*;
    fn span() -> Span {
        Span::from_range(FileId::from_raw(std::num::NonZeroU16::new(71).unwrap()), 3..9)
    }
    #[test]
    fn batch_f_html_union_success_preserves_presence_and_tokens() {
        let on_off = AttrKind::OnOffOrNoneOrEnum(&["sentences", "words", "characters"]);
        for (value, expected) in [
            (Value::Bool(true), "on"),
            (Value::Bool(false), "off"),
            (Value::None, "none"),
            (Value::Str("sentences".into()), "sentences"),
            (Value::Str("words".into()), "words"),
            (Value::Str("characters".into()), "characters"),
        ] {
            assert_eq!(
                cast_attr(on_off, &value, span()).unwrap().as_deref(),
                Some(expected)
            );
        }
        let presence = AttrKind::PresenceOr(&["until-found"]);
        assert_eq!(
            cast_attr(presence, &Value::Bool(true), span()).unwrap().as_deref(),
            Some("")
        );
        assert_eq!(cast_attr(presence, &Value::Bool(false), span()).unwrap(), None);
        assert_eq!(
            cast_attr(presence, &Value::Str("until-found".into()), span())
                .unwrap()
                .as_deref(),
            Some("until-found")
        );
    }
    #[test]
    fn batch_f_html_union_rejection_keeps_diagnostic_and_span() {
        for (kind, value, expected) in [
            (
                AttrKind::OnOffOrNoneOrEnum(&["words"]),
                Value::Str("bad".into()),
                "Expected(\"words\")",
            ),
            (
                AttrKind::OnOffOrNoneOrEnum(&["words"]),
                Value::Int(1),
                "ExpectedFound(\"words\", integer)",
            ),
            (
                AttrKind::OnOffOrNoneOrEnum(&["words"]),
                Value::Content(Content::text("x")),
                "ExpectedFound(\"words\", content)",
            ),
            (
                AttrKind::PresenceOr(&["until-found"]),
                Value::None,
                "ExpectedFound(\"until-found\", none)",
            ),
            (
                AttrKind::PresenceOr(&["until-found"]),
                Value::Str("bad".into()),
                "Expected(\"until-found\")",
            ),
            (
                AttrKind::PresenceOr(&["until-found"]),
                Value::Int(1),
                "ExpectedFound(\"until-found\", integer)",
            ),
        ] {
            let errors = cast_attr(kind, &value, span()).unwrap_err();
            assert_eq!(errors.len(), 1);
            assert_eq!(crate::entities::source_result::described(&errors[0]), expected);
            assert_eq!(errors[0].span, span());
        }
    }
}

//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/shell/catalog.md
//! @prompt-hash 5e784287
//! @layer L2
//! @updated 2026-12-03
//!
//! The message catalog engine (ADR-0133): locale selection, the embedded
//! catalogs, argument rendering and template filling.

use typst_core::entities::source_result::{Message, MessageArg};

/// The language a diagnostic message is rendered in (ADR-0133). English is the
/// canonical text, equal to the pinned vanilla.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Locale {
    /// The vanilla text.
    #[default]
    En,
    /// Brazilian Portuguese, a translation of the English text.
    PtBr,
}

/// One locale's catalog, read from its embedded JSON file.
struct Catalog {
    messages: std::collections::HashMap<String, String>,
    labels: std::collections::HashMap<String, String>,
    types: std::collections::HashMap<String, String>,
    conjunction: String,
    conjunction_and: String,
    oxford_comma: bool,
}

impl Catalog {
    fn parse(json: &str) -> Self {
        let root: serde_json::Value =
            serde_json::from_str(json).expect("embedded locale catalog is valid JSON");
        let table = |name: &str| -> std::collections::HashMap<String, String> {
            root.get(name)
                .and_then(serde_json::Value::as_object)
                .map(|object| {
                    object
                        .iter()
                        .filter_map(|(key, value)| {
                            Some((key.clone(), value.as_str()?.to_string()))
                        })
                        .collect()
                })
                .unwrap_or_default()
        };
        Self {
            messages: table("messages"),
            labels: table("labels"),
            types: table("types"),
            conjunction: root
                .get("conjunction")
                .and_then(serde_json::Value::as_str)
                .unwrap_or("or")
                .to_string(),
            conjunction_and: root
                .get("conjunction_and")
                .and_then(serde_json::Value::as_str)
                .unwrap_or("and")
                .to_string(),
            oxford_comma: root
                .get("oxford_comma")
                .and_then(serde_json::Value::as_bool)
                .unwrap_or(true),
        }
    }

    fn type_name(&self, name: &str) -> String {
        self.types.get(name).cloned().unwrap_or_else(|| name.to_string())
    }

    /// `a`; `a or b`; `a, b, or c` (the comma before the conjunction is the
    /// locale's rule).
    fn list(&self, items: &[String]) -> String {
        let items: Vec<String> = items.iter().map(|item| self.type_name(item)).collect();
        self.join(&items, &self.conjunction)
    }

    /// `"a"`; `"a" and "b"`; `"a", "b", and "c"`: quoted words joined with
    /// the locale's "and".
    fn quoted_and(&self, items: &[String]) -> String {
        let items: Vec<String> = items.iter().map(|item| format!("\"{item}\"")).collect();
        self.join(&items, &self.conjunction_and)
    }

    fn join(&self, items: &[String], conjunction: &str) -> String {
        match items {
            [] => String::new(),
            [only] => only.clone(),
            [first, second] => format!("{first} {conjunction} {second}"),
            [init @ .., last] => {
                let comma = if self.oxford_comma { "," } else { "" };
                format!("{}{comma} {conjunction} {last}", init.join(", "))
            }
        }
    }
}

const EN_CATALOG: &str = include_str!("../locales/en.json");
const PT_BR_CATALOG: &str = include_str!("../locales/pt-BR.json");

fn catalog(locale: Locale) -> &'static Catalog {
    static EN: std::sync::OnceLock<Catalog> = std::sync::OnceLock::new();
    static PT_BR: std::sync::OnceLock<Catalog> = std::sync::OnceLock::new();
    match locale {
        Locale::En => EN.get_or_init(|| Catalog::parse(EN_CATALOG)),
        Locale::PtBr => PT_BR.get_or_init(|| Catalog::parse(PT_BR_CATALOG)),
    }
}

fn render_arg(arg: &MessageArg, catalog: &Catalog, locale: Locale) -> String {
    match arg {
        MessageArg::Nested(message) => render_message(message, locale),
        MessageArg::Joined(messages) => messages
            .iter()
            .map(|message| render_message(message, locale))
            .collect::<Vec<_>>()
            .join(", "),
        MessageArg::Name(text)
        | MessageArg::Repr(text)
        | MessageArg::Text(text)
        | MessageArg::External(text) => text.clone(),
        MessageArg::Type(name) => catalog.type_name(name),
        MessageArg::Types(items) => catalog.list(items),
        MessageArg::QuotedAnd(items) => catalog.quoted_and(items),
        MessageArg::Int(number) => number.to_string(),
    }
}

/// Fill `{0}`, `{1}`, … of `template` from `args`, in one pass (inserted
/// text is never scanned again).
fn fill(template: &str, args: &[String]) -> String {
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let tail = &rest[open..];
        let index = tail.find('}').and_then(|close| {
            let value = tail[1..close].parse::<usize>().ok()?;
            Some((value, close))
        });
        match index {
            Some((value, close)) => {
                if let Some(arg) = args.get(value) {
                    out.push_str(arg);
                }
                rest = &tail[close + 1..];
            }
            None => {
                out.push('{');
                rest = &tail[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// A piece of presentation text around a message: severity names, the hint
/// label and the trace lines. They live in the catalogs' `labels` section,
/// apart from the message keys, because they are not messages (ADR-0133 §3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LabelKey {
    /// The severity name of an error.
    Error,
    /// The severity name of a warning.
    Warning,
    /// The label that introduces a hint.
    Hint,
    /// `while calling `{0}`` (a named function).
    TraceCallNamed,
    /// `while calling function` (an anonymous call).
    TraceCall,
    /// `while showing {0} element`.
    TraceShow,
    /// `while importing `{0}``.
    TraceImport,
    /// `while including `{0}``.
    TraceInclude,
    /// `{0} at {1}:{2}:{3}`: a trace line with its position.
    TraceAt,
    /// `{0} (source unavailable)`.
    TraceUnavailable,
}

impl LabelKey {
    /// Every label, in catalog order.
    pub const ALL: [LabelKey; 10] = [
        LabelKey::Error,
        LabelKey::Warning,
        LabelKey::Hint,
        LabelKey::TraceCallNamed,
        LabelKey::TraceCall,
        LabelKey::TraceShow,
        LabelKey::TraceImport,
        LabelKey::TraceInclude,
        LabelKey::TraceAt,
        LabelKey::TraceUnavailable,
    ];

    /// The key of the label in the `labels` section.
    pub fn name(self) -> &'static str {
        match self {
            LabelKey::Error => "error",
            LabelKey::Warning => "warning",
            LabelKey::Hint => "hint",
            LabelKey::TraceCallNamed => "trace_call_named",
            LabelKey::TraceCall => "trace_call",
            LabelKey::TraceShow => "trace_show",
            LabelKey::TraceImport => "trace_import",
            LabelKey::TraceInclude => "trace_include",
            LabelKey::TraceAt => "trace_at",
            LabelKey::TraceUnavailable => "trace_unavailable",
        }
    }

    /// How many `{n}` placeholders the label's template has.
    pub fn arity(self) -> usize {
        match self {
            LabelKey::Error
            | LabelKey::Warning
            | LabelKey::Hint
            | LabelKey::TraceCall => 0,
            LabelKey::TraceCallNamed
            | LabelKey::TraceShow
            | LabelKey::TraceImport
            | LabelKey::TraceInclude => 1,
            LabelKey::TraceUnavailable => 1,
            LabelKey::TraceAt => 4,
        }
    }
}

/// Render a label for `locale`, filling `{0}`, `{1}`, … from `args`; a label
/// missing from the locale falls back to English.
pub fn render_label(label: LabelKey, args: &[&str], locale: Locale) -> String {
    let name = label.name();
    let template = catalog(locale)
        .labels
        .get(name)
        .or_else(|| catalog(Locale::En).labels.get(name));
    let Some(template) = template else { return name.to_string() };
    let args: Vec<String> = args.iter().map(|arg| (*arg).to_string()).collect();
    fill(template, &args)
}

/// Render a keyed message for `locale`; a key missing from the locale falls
/// back to English.
pub fn render_message(message: &Message, locale: Locale) -> String {
    let name = message.key.name();
    let catalog_for_locale = catalog(locale);
    let template = catalog_for_locale
        .messages
        .get(name)
        .or_else(|| catalog(Locale::En).messages.get(name));
    let Some(template) = template else { return name.to_string() };
    let args: Vec<String> = message
        .args
        .iter()
        .map(|arg| render_arg(arg, catalog_for_locale, locale))
        .collect();
    fill(template, &args)
}

#[cfg(test)]
mod tests {
    use super::*;
    use typst_core::entities::source_result::MessageKey;

    fn msg(key: MessageKey, args: Vec<MessageArg>) -> Message {
        Message::new(key, args)
    }

    fn placeholders(template: &str) -> Vec<usize> {
        let mut found = Vec::new();
        let mut rest = template;
        while let Some(open) = rest.find('{') {
            let close = rest[open..].find('}').expect("closed placeholder") + open;
            found.push(rest[open + 1..close].parse().expect("numeric placeholder"));
            rest = &rest[close + 1..];
        }
        found.sort_unstable();
        found.dedup();
        found
    }

    fn arity_table() -> std::collections::HashMap<String, usize> {
        let root: serde_json::Value = serde_json::from_str(EN_CATALOG).unwrap();
        root["arity"]
            .as_object()
            .unwrap()
            .iter()
            .map(|(key, value)| (key.clone(), value.as_u64().unwrap() as usize))
            .collect()
    }

    fn key_set(table: &serde_json::Value) -> std::collections::BTreeSet<String> {
        table.as_object().unwrap().keys().cloned().collect()
    }

    fn declared_keys() -> std::collections::BTreeSet<String> {
        MessageKey::ALL.iter().map(|key| key.name().to_string()).collect()
    }

    #[test]
    fn adr0133_key_sets_of_the_enumeration_and_the_catalogs_are_equal() {
        let declared = declared_keys();
        assert_eq!(declared.len(), MessageKey::ALL.len(), "MessageKey names are unique");
        let en: serde_json::Value = serde_json::from_str(EN_CATALOG).unwrap();
        let pt: serde_json::Value = serde_json::from_str(PT_BR_CATALOG).unwrap();
        assert_eq!(
            key_set(&en["messages"]),
            declared,
            "en.json messages differ from MessageKey::ALL"
        );
        assert_eq!(
            key_set(&en["arity"]),
            declared,
            "en.json arity differs from MessageKey::ALL"
        );
        assert_eq!(
            key_set(&pt["messages"]),
            declared,
            "pt-BR.json messages differ from MessageKey::ALL"
        );
    }

    #[test]
    fn adr0133_every_origin_names_a_key_and_a_reason() {
        let declared = declared_keys();
        let en: serde_json::Value = serde_json::from_str(EN_CATALOG).unwrap();
        for (key, entry) in en["origin"].as_object().unwrap() {
            assert!(declared.contains(key), "origin names unknown key {key}");
            let kind = entry["kind"].as_str().unwrap_or_default();
            assert!(
                kind == "crystalline-only" || kind == "crystalline-improvement",
                "{key}: unknown origin kind {kind:?}"
            );
            assert!(
                entry["reason"].as_str().is_some_and(|reason| !reason.is_empty()),
                "{key}: origin without a reason"
            );
        }
    }

    #[test]
    fn adr0133_every_key_has_an_english_template_and_arity() {
        let en = catalog(Locale::En);
        let arity = arity_table();
        for key in MessageKey::ALL {
            assert!(en.messages.contains_key(key.name()), "en lacks {}", key.name());
            assert!(arity.contains_key(key.name()), "arity lacks {}", key.name());
        }
    }

    #[test]
    fn adr0133_placeholders_match_arity_in_both_locales() {
        let arity = arity_table();
        for locale in [Locale::En, Locale::PtBr] {
            for (name, template) in &catalog(locale).messages {
                let expected: Vec<usize> = (0..arity[name]).collect();
                assert_eq!(placeholders(template), expected, "{locale:?} {name}");
            }
        }
    }

    #[test]
    fn adr0133_label_sets_of_the_enumeration_and_the_catalogs_are_equal() {
        let declared: std::collections::BTreeSet<String> =
            LabelKey::ALL.iter().map(|label| label.name().to_string()).collect();
        assert_eq!(declared.len(), LabelKey::ALL.len(), "LabelKey names are unique");
        let en: serde_json::Value = serde_json::from_str(EN_CATALOG).unwrap();
        let pt: serde_json::Value = serde_json::from_str(PT_BR_CATALOG).unwrap();
        assert_eq!(
            key_set(&en["labels"]),
            declared,
            "en.json labels differ from LabelKey::ALL"
        );
        assert_eq!(
            key_set(&pt["labels"]),
            declared,
            "pt-BR.json labels differ from LabelKey::ALL"
        );
    }

    #[test]
    fn adr0133_label_placeholders_match_in_both_locales() {
        for locale in [Locale::En, Locale::PtBr] {
            for label in LabelKey::ALL {
                let template = &catalog(locale).labels[label.name()];
                let expected: Vec<usize> = (0..label.arity()).collect();
                assert_eq!(
                    placeholders(template),
                    expected,
                    "{locale:?} {}",
                    label.name()
                );
            }
        }
    }

    #[test]
    fn adr0133_labels_render_in_both_locales() {
        assert_eq!(render_label(LabelKey::Error, &[], Locale::En), "error");
        assert_eq!(render_label(LabelKey::Warning, &[], Locale::PtBr), "aviso");
        assert_eq!(render_label(LabelKey::Hint, &[], Locale::PtBr), "dica");
        assert_eq!(
            render_label(LabelKey::TraceCallNamed, &["f"], Locale::En),
            "while calling `f`"
        );
        assert_eq!(
            render_label(LabelKey::TraceCallNamed, &["f"], Locale::PtBr),
            "ao chamar `f`"
        );
        assert_eq!(
            render_label(LabelKey::TraceCall, &[], Locale::PtBr),
            "ao chamar a função"
        );
        assert_eq!(
            render_label(LabelKey::TraceAt, &["x", "a.typ", "1", "2"], Locale::PtBr),
            "x em a.typ:1:2"
        );
    }

    #[test]
    fn adr0133_english_golden() {
        use MessageArg::*;
        let render = |m: Message| render_message(&m, Locale::En);
        assert_eq!(
            render(msg(MessageKey::MissingArgument, vec![Name("value".into())])),
            "missing argument: value"
        );
        assert_eq!(
            render(msg(
                MessageKey::ExpectedFound,
                vec![
                    Types(vec!["integer".into(), "boolean".into(), "string".into()]),
                    Type("length".into())
                ]
            )),
            "expected integer, boolean, or string, found length"
        );
        assert_eq!(
            render(msg(
                MessageKey::ExpectedFound,
                vec![Types(vec!["integer".into()]), Type("none".into())]
            )),
            "expected integer, found none"
        );
        assert_eq!(
            render(msg(
                MessageKey::ExpectedFound,
                vec![Types(vec!["float".into(), "string".into()]), Type("none".into())]
            )),
            "expected float or string, found none"
        );
        assert_eq!(
            render(msg(MessageKey::BaseOutOfRange, vec![Int(2), Int(36)])),
            "base must be between 2 and 36"
        );
        assert_eq!(
            render(msg(MessageKey::InvalidFloat, vec![Text("{0}".into())])),
            "invalid float: {0}",
            "inserted text is never scanned again"
        );
        assert_eq!(
            render(msg(MessageKey::PositionalNamed, vec![Name("value".into())])),
            "the argument `value` is positional"
        );
    }

    #[test]
    fn adr0133_portuguese_golden() {
        use MessageArg::*;
        let render = |m: Message| render_message(&m, Locale::PtBr);
        assert_eq!(
            render(msg(
                MessageKey::ExpectedFound,
                vec![
                    Types(vec!["integer".into(), "boolean".into(), "string".into()]),
                    Type("relative length".into())
                ]
            )),
            "esperado inteiro, booleano ou texto, encontrado comprimento relativo"
        );
        assert_eq!(
            render(msg(
                MessageKey::ExpectedFound,
                vec![
                    Types(vec!["integer".into(), "float".into()]),
                    Type("string".into())
                ]
            )),
            "esperado inteiro ou float, encontrado texto"
        );
        assert_eq!(
            render(msg(MessageKey::InvalidFloat, vec![External("x".into())])),
            "número de ponto flutuante inválido: x"
        );
        assert_eq!(
            render(msg(MessageKey::NumberMustNotBeZero, vec![])),
            "o número não pode ser zero"
        );
    }

    #[test]
    fn adr0133_quoted_and_lists_follow_the_vanilla_and_the_locale() {
        use MessageArg::*;
        let keys = |items: &[&str]| {
            QuotedAnd(items.iter().map(|item| item.to_string()).collect())
        };
        let message = |items: &[&str]| {
            msg(MessageKey::UnexpectedKeyValid, vec![Repr("\"x\"".into()), keys(items)])
        };
        assert_eq!(
            render_message(&message(&["a"]), Locale::En),
            "unexpected key \"x\", valid keys are \"a\""
        );
        assert_eq!(
            render_message(&message(&["a", "b"]), Locale::En),
            "unexpected key \"x\", valid keys are \"a\" and \"b\""
        );
        assert_eq!(
            render_message(&message(&["a", "b", "c"]), Locale::En),
            "unexpected key \"x\", valid keys are \"a\", \"b\", and \"c\""
        );
        assert_eq!(
            render_message(&message(&["a", "b", "c"]), Locale::PtBr),
            "chave inesperada \"x\", as chaves válidas são \"a\", \"b\" e \"c\""
        );
    }

    #[test]
    fn adr0133_missing_portuguese_key_falls_back_to_english() {
        let mut pt = Catalog::parse(PT_BR_CATALOG);
        pt.messages.remove("TryUsingFloat");
        assert!(!pt.messages.contains_key("TryUsingFloat"));
        let en = catalog(Locale::En);
        let name = MessageKey::TryUsingFloat.name();
        let template = pt.messages.get(name).or_else(|| en.messages.get(name));
        assert_eq!(
            template.map(String::as_str),
            Some("try using a floating point number")
        );
    }
}

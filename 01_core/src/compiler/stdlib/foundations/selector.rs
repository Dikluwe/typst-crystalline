//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/foundations/selector.md
//! @prompt-hash 9bdac11e
//! @layer L1
//! @updated 2026-10-06

use std::ptr::fn_addr_eq;

use crate::compiler::eval::operators::error_formatting::vanilla_type_name;
use crate::compiler::eval::EvalContext;
use crate::compiler::stdlib::structural::native_math_equation;
use crate::compiler::stdlib::{
    expect_no_named, native_figure, native_footnote, native_heading,
    native_metadata as native_metadata_func, native_outline_entry, native_table,
};
use crate::entities::args::Args;
use crate::entities::element_kind::ElementKind;
use crate::entities::file_id::FileId;
use crate::entities::label::Label;
use crate::entities::selector::Selector;
use crate::entities::source_result::{
    Message, MessageArg, MessageKey, SourceDiagnostic, SourceResult,
};
use crate::entities::span::Span;
use crate::entities::value::Value;

pub fn native_selector(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    expect_no_named(&args.named)?;
    let value_span = args
        .occurrences
        .as_ref()
        .and_then(|items| items.iter().find(|item| item.name.is_none()))
        .map(|item| item.value_span)
        .filter(|span| !span.is_detached())
        .unwrap_or(args.span);
    match args.items.as_slice() {
        [Value::Func(f)] if is_table_cell(f) => {
            Ok(Value::Selector(Selector::NativeElement(f.clone())))
        }
        [Value::Selector(selector)] => Ok(Value::Selector(selector.clone())),
        [Value::Regex(regex)] => {
            check_regex_selector(regex, value_span)?;
            Ok(Value::Selector(Selector::Regex(regex.clone())))
        }
        [Value::Str(text)] if text.is_empty() => {
            Err(plain(value_span, MessageKey::TextSelectorEmpty))
        }
        [Value::Str(s)]
            if matches!(
                (s.len() >= 2, s.starts_with('<'), s.ends_with('>')),
                (true, true, true)
            ) =>
        {
            Ok(Value::Selector(Selector::Label(Label(s[1..s.len() - 1].to_string()))))
        }
        [Value::Str(kind_str)] => ElementKind::from_name(kind_str.as_str())
            .map(|kind| Value::Selector(Selector::Kind(kind)))
            .ok_or_else(|| unknown_kind(kind_str)),
        [Value::Func(f)] => element_kind_of_native_func(f)
            .map(|kind| Value::Selector(Selector::Kind(kind)))
            .or_else(|| {
                crate::compiler::eval::bindings::native_element_fields(f)
                    .map(|_| Value::Selector(Selector::NativeElement(f.clone())))
            })
            .ok_or_else(|| {
                plain(value_span, MessageKey::OnlyElementFunctionsAsSelectors)
            }),
        [other] => Err(expected_found(
            &["string", "function", "label", "regex", "location", "selector"],
            other,
        )),
        _ => Err(arity_error(args.items.len(), &["target"])),
    }
}

/// Refuses a regex that cannot select any text.
pub(in crate::compiler) fn check_regex_selector(
    regex: &crate::entities::regex::Regex,
    span: Span,
) -> SourceResult<()> {
    if regex.pattern().is_empty() {
        return Err(plain(span, MessageKey::RegexSelectorEmpty));
    }
    if regex.is_match("") {
        return Err(plain(span, MessageKey::RegexMatchesEmpty));
    }
    Ok(())
}

/// A keyed error without arguments at `span`.
fn plain(span: Span, key: MessageKey) -> Vec<SourceDiagnostic> {
    vec![SourceDiagnostic::error(span, Message::new(key, vec![]))]
}

/// `expected {accepted}, found {type of found}`, at no particular span.
fn expected_found(accepted: &[&str], found: &Value) -> Vec<SourceDiagnostic> {
    vec![SourceDiagnostic::error(
        Span::detached(),
        Message::new(
            MessageKey::ExpectedFound,
            vec![
                MessageArg::Types(accepted.iter().map(|name| name.to_string()).collect()),
                MessageArg::Type(vanilla_type_name(found).to_string()),
            ],
        ),
    )]
}

/// The language's report of a wrong number of positional arguments: the
/// first parameter not given when too few, otherwise an unexpected argument.
fn arity_error(given: usize, names: &[&str]) -> Vec<SourceDiagnostic> {
    match names.get(given) {
        Some(name) => vec![SourceDiagnostic::error(
            Span::detached(),
            Message::new(
                MessageKey::MissingArgument,
                vec![MessageArg::Name((*name).into())],
            ),
        )],
        None => plain(Span::detached(), MessageKey::UnexpectedArgument),
    }
}

/// A string selector that names no element kind.
fn unknown_kind(kind: &str) -> Vec<SourceDiagnostic> {
    vec![SourceDiagnostic::error(
        Span::detached(),
        Message::new(
            MessageKey::UnknownSelectorKind,
            vec![MessageArg::Text(kind.to_string())],
        ),
    )]
}

fn is_table_cell(f: &crate::entities::func::Func) -> bool {
    f.native_fn_addr().is_some_and(|addr| {
        fn_addr_eq(
            addr,
            crate::compiler::stdlib::native_table_cell as fn(_, _, _, _) -> _,
        )
    })
}

pub(crate) fn element_kind_of_native_func(
    f: &crate::entities::func::Func,
) -> Option<ElementKind> {
    let addr = f.native_fn_addr()?;
    if fn_addr_eq(addr, native_heading as fn(_, _, _, _) -> _) {
        Some(ElementKind::Heading)
    } else if fn_addr_eq(addr, native_footnote as fn(_, _, _, _) -> _) {
        Some(ElementKind::Footnote)
    } else if fn_addr_eq(addr, native_figure as fn(_, _, _, _) -> _) {
        Some(ElementKind::Figure)
    } else if fn_addr_eq(addr, native_table as fn(_, _, _, _) -> _) {
        Some(ElementKind::Table)
    } else if fn_addr_eq(addr, native_metadata_func as fn(_, _, _, _) -> _) {
        Some(ElementKind::Metadata)
    } else if fn_addr_eq(addr, native_outline_entry as fn(_, _, _, _) -> _) {
        Some(ElementKind::OutlineEntry)
    } else if fn_addr_eq(addr, native_math_equation as fn(_, _, _, _) -> _) {
        Some(ElementKind::Equation)
    } else {
        None
    }
}

pub(super) fn parse_selector_arg(items: &[Value]) -> SourceResult<Selector> {
    match items {
        [Value::Func(f)] if is_table_cell(f) => Ok(Selector::NativeElement(f.clone())),
        [Value::Str(s)]
            if matches!(
                (s.len() >= 2, s.starts_with('<'), s.ends_with('>')),
                (true, true, true)
            ) =>
        {
            Ok(Selector::Label(Label(s[1..s.len() - 1].to_string())))
        }
        [Value::Str(kind_str)] => ElementKind::from_name(kind_str.as_str())
            .map(Selector::Kind)
            .ok_or_else(|| unknown_kind(kind_str)),
        [Value::Location(loc)] => Ok(Selector::Location(*loc)),
        [Value::Selector(sel)] => Ok(sel.clone()),
        [Value::Label(label)] => Ok(Selector::Label(label.clone())),
        [Value::Func(f)] => element_kind_of_native_func(f)
            .map(Selector::Kind)
            .or_else(|| {
                crate::compiler::eval::bindings::native_element_fields(f)
                    .map(|_| Selector::NativeElement(f.clone()))
            })
            .ok_or_else(|| {
                plain(Span::detached(), MessageKey::OnlyElementFunctionsAsSelectors)
            }),
        [other] => {
            Err(expected_found(&["label", "function", "location", "selector"], other))
        }
        [] | [_, _, ..] => Err(arity_error(items.len(), &["target"])),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entities::element_kind::ElementKind;
    use crate::entities::selector::Selector;

    fn ctx() -> EvalContext {
        EvalContext::new()
    }

    #[test]
    fn table_cell_selector_partial_error_uses_value_span() {
        let cell = crate::entities::func::Func::native(
            "cell",
            crate::compiler::stdlib::native_table_cell,
        )
        .with(Args::positional(vec![]));
        let value_span = Span::from_range(tfid(), 9..30);
        let args = Args::from_occurrences(
            Span::from_range(tfid(), 8..31),
            vec![crate::entities::args::ArgOccurrence {
                name: None,
                value: Value::Func(cell),
                span: value_span,
                value_span,
            }],
        );
        let error = native_selector(&mut ctx(), &args, &NullWorld::default(), tfid())
            .unwrap_err();
        assert_eq!(error[0].span, value_span);
        assert_eq!(
            crate::compiler::stdlib::calc::described(&error[0]),
            "OnlyElementFunctionsAsSelectors"
        );
    }

    #[test]
    fn table_cell_selector_aliases_use_executable_identity() {
        let cell = crate::entities::func::Func::native(
            "cell",
            crate::compiler::stdlib::native_table_cell,
        );
        let alias = crate::entities::func::Func::native(
            "alias",
            crate::compiler::stdlib::native_table_cell,
        );
        let fake = crate::entities::func::Func::native(
            "cell",
            crate::compiler::stdlib::native_heading,
        );
        let convert = |function| {
            native_selector(
                &mut ctx(),
                &Args::positional(vec![Value::Func(function)]),
                &NullWorld::default(),
                tfid(),
            )
            .unwrap()
        };
        let bare = convert(cell);
        let renamed = convert(alias);
        assert_eq!(crate::compiler::eval::repr::repr_value(&renamed), "cell");
        assert!(crate::compiler::eval::operators::equality::values_eq(&bare, &renamed));
        assert!(!crate::compiler::eval::operators::equality::values_eq(
            &bare,
            &convert(fake)
        ));
    }

    #[test]
    fn table_cell_selector_bare_preserves_absent_group() {
        let cell = crate::entities::func::Func::native(
            "cell",
            crate::compiler::stdlib::native_table_cell,
        );
        let bare = native_selector(
            &mut ctx(),
            &Args::positional(vec![Value::Func(cell.clone())]),
            &NullWorld::default(),
            tfid(),
        )
        .unwrap();
        assert_eq!(crate::compiler::eval::repr::repr_value(&bare), "cell");
        let empty = Value::Selector(
            crate::compiler::eval::bindings::eval_element_where(
                &cell,
                &Args::positional(vec![]),
            )
            .unwrap(),
        );
        assert_eq!(crate::compiler::eval::repr::repr_value(&empty), "cell.where(:)");
        assert!(!crate::compiler::eval::operators::equality::values_eq(&bare, &empty));
    }

    #[test]
    fn p1339_selector_and_parser_preserve_element_group() {
        let expected = Selector::Element {
            function: crate::entities::func::Func::native(
                "text",
                crate::compiler::stdlib::native_text,
            ),
            fields: [("text".into(), Value::Str("body".into()))].into_iter().collect(),
        };
        let input = Value::Selector(expected.clone());
        let result = native_selector(
            &mut ctx(),
            &Args::positional(vec![input.clone()]),
            &NullWorld::default(),
            tfid(),
        )
        .unwrap();
        assert_eq!(result, input);
        assert_eq!(parse_selector_arg(&[input]).unwrap(), expected);
    }
    fn tfid() -> FileId {
        FileId::from_raw(std::num::NonZeroU16::new(1).unwrap())
    }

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
            tfid()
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

    // ── P1043: Pares de independência testcase() para query.rs:164 e query.rs:238 ─

    #[test]
    fn p1043_selector_str_label_valid_isolada() {
        // 164 - C1=T, C2=T, C3=T: s.len() >= 2 && starts_with('<') && ends_with('>') -> Selector::Label
        let mut c = ctx();
        let args = Args::positional(vec![Value::Str("<my-label>".into())]);
        let res = native_selector(&mut c, &args, &NullWorld::default(), tfid()).unwrap();
        assert!(matches!(res, Value::Selector(Selector::Label(l)) if l.0 == "my-label"));
    }

    #[test]
    fn p1043_selector_str_label_too_short_isolada() {
        // 164 - C1=F, C2=_, C3=_: s.len() < 2 -> falls through to Kind check -> Err
        let mut c = ctx();
        let args = Args::positional(vec![Value::Str("<".into())]);
        let res = native_selector(&mut c, &args, &NullWorld::default(), tfid());
        assert!(res.is_err());
    }

    #[test]
    fn p1043_selector_str_element_kind_isolada() {
        // 164 - C1=T, C2=F, C3=_: s.len() >= 2 && !starts_with('<') -> Selector::Kind
        let mut c = ctx();
        let args = Args::positional(vec![Value::Str("heading".into())]);
        let res = native_selector(&mut c, &args, &NullWorld::default(), tfid()).unwrap();
        assert!(matches!(res, Value::Selector(Selector::Kind(ElementKind::Heading))));
    }

    #[test]
    fn p1043_selector_str_label_missing_close_isolada() {
        // 164 - C1=T, C2=T, C3=F: s.len() >= 2 && starts_with('<') && !ends_with('>') -> falls through -> Err
        let mut c = ctx();
        let args = Args::positional(vec![Value::Str("<heading".into())]);
        let res = native_selector(&mut c, &args, &NullWorld::default(), tfid());
        assert!(res.is_err());
    }

    #[test]
    fn p1043_query_str_label_valid_isolada() {
        // 238 - C1=T, C2=T, C3=T: s.len() >= 2 && starts_with('<') && ends_with('>') -> Selector::Label
        let res = parse_selector_arg(&[Value::Str("<sec>".into())]).unwrap();
        assert!(matches!(res, Selector::Label(l) if l.0 == "sec"));
    }

    #[test]
    fn p1043_query_str_label_too_short_isolada() {
        // 238 - C1=F, C2=_, C3=_: s.len() < 2 -> falls through to Kind check -> Err
        let res = parse_selector_arg(&[Value::Str("<".into())]);
        assert!(res.is_err());
    }

    #[test]
    fn p1043_query_str_element_kind_isolada() {
        // 238 - C1=T, C2=F, C3=_: s.len() >= 2 && !starts_with('<') -> Selector::Kind
        let res = parse_selector_arg(&[Value::Str("figure".into())]).unwrap();
        assert!(matches!(res, Selector::Kind(ElementKind::Figure)));
    }

    #[test]
    fn p1043_query_str_label_missing_close_isolada() {
        // 238 - C1=T, C2=T, C3=F: s.len() >= 2 && starts_with('<') && !ends_with('>') -> falls through -> Err
        let res = parse_selector_arg(&[Value::Str("<figure".into())]);
        assert!(res.is_err());
    }

    #[test]
    fn p1285_native_selector_preserva_selector_por_identidade() {
        let expected = Selector::Where {
            base: Box::new(Selector::Kind(ElementKind::Heading)),
            field: "level".into(),
            value: Box::new(Value::Int(1)),
        };
        let args = Args::positional(vec![Value::Selector(expected.clone())]);
        let actual =
            native_selector(&mut ctx(), &args, &NullWorld::default(), tfid()).unwrap();

        assert_eq!(actual, Value::Selector(expected));
    }

    #[test]
    fn p1285_native_selector_converte_regex_valida_em_selector() {
        let regex = crate::entities::regex::Regex::new("f.o").unwrap();
        let args = Args::positional(vec![Value::Regex(regex.clone())]);
        let actual =
            native_selector(&mut ctx(), &args, &NullWorld::default(), tfid()).unwrap();

        assert_eq!(actual, Value::Selector(Selector::Regex(regex)));
    }

    #[test]
    fn p1285_native_selector_distingue_tres_diagnosticos_de_vazio() {
        fn message(value: Value) -> String {
            let args = Args::positional(vec![value]);
            let diagnostic =
                native_selector(&mut ctx(), &args, &NullWorld::default(), tfid())
                    .unwrap_err()
                    .remove(0);
            crate::compiler::stdlib::calc::described(&diagnostic)
        }

        assert_eq!(message(Value::Str("".into())), "TextSelectorEmpty");
        assert_eq!(
            message(Value::Regex(crate::entities::regex::Regex::new("").unwrap())),
            "RegexSelectorEmpty"
        );
        assert_eq!(
            message(Value::Regex(crate::entities::regex::Regex::new("a*").unwrap())),
            "RegexMatchesEmpty"
        );
    }
    #[test]
    fn equation_native_selector_preserves_identity_for_aliases() {
        let Value::Module(math) = crate::compiler::stdlib::make_math_module() else {
            panic!("math must be a module");
        };
        let Some(Value::Func(equation)) = math.scope().get("equation") else {
            panic!("math.equation must be a function");
        };
        let alias = crate::entities::func::Func::native(
            "alias",
            equation.native_fn_addr().unwrap(),
        );
        for function in [equation.clone(), alias] {
            let value = Value::Func(function);
            assert_eq!(
                parse_selector_arg(std::slice::from_ref(&value)).unwrap(),
                Selector::Kind(ElementKind::Equation),
            );
            let selector = native_selector(
                &mut ctx(),
                &Args::positional(vec![value]),
                &NullWorld::default(),
                tfid(),
            )
            .unwrap();
            assert_eq!(selector, Value::Selector(Selector::Kind(ElementKind::Equation)));
        }
        let same_name = Value::Func(crate::entities::func::Func::native(
            "math.equation",
            native_heading,
        ));
        assert_eq!(
            parse_selector_arg(&[same_name]).unwrap(),
            Selector::Kind(ElementKind::Heading),
        );
    }
}

#[cfg(test)]
mod batch_f_tests {
    use super::*;

    #[test]
    fn batch_f_selector_slice_cardinality_and_singleton_errors() {
        for len in [0, 2, 3, 16] {
            let errors = parse_selector_arg(&vec![Value::Int(7); len]).unwrap_err();
            let expected = if len == 0 {
                Message::new(
                    MessageKey::MissingArgument,
                    vec![MessageArg::Name("target".into())],
                )
            } else {
                Message::new(MessageKey::UnexpectedArgument, vec![])
            };
            assert_eq!(Some(errors[0].message.clone()), Some(expected));
            assert!(errors[0].span.is_detached());
        }
        let errors = parse_selector_arg(&[Value::Int(7)]).unwrap_err();
        assert_eq!(
            Some(errors[0].message.clone()),
            Some(Message::new(
                MessageKey::ExpectedFound,
                vec![
                    MessageArg::Types(vec![
                        "label".into(),
                        "function".into(),
                        "location".into(),
                        "selector".into()
                    ]),
                    MessageArg::Type("integer".into()),
                ]
            ))
        );
        assert_eq!(
            parse_selector_arg(&[Value::Label(Label("x".into()))]).unwrap(),
            Selector::Label(Label("x".into()))
        );
    }
    #[test]
    fn batch_f_selector_singleton_keeps_complete_filter_and_guard_residuals() {
        let function = crate::entities::func::Func::native("alias", native_heading);
        let selector = Selector::Element {
            function: function.clone(),
            fields: vec![
                ("level".into(), Value::Int(2)),
                ("outlined".into(), Value::Bool(false)),
            ]
            .into(),
        };
        assert_eq!(
            parse_selector_arg(&[Value::Selector(selector.clone())]).unwrap(),
            selector
        );
        assert_eq!(
            parse_selector_arg(&[Value::Func(function)]).unwrap(),
            Selector::Kind(ElementKind::Heading)
        );
        assert_eq!(
            parse_selector_arg(&[Value::Str("<x>".into())]).unwrap(),
            Selector::Label(Label("x".into()))
        );
        assert_eq!(
            parse_selector_arg(&[Value::Str("heading".into())]).unwrap(),
            Selector::Kind(ElementKind::Heading)
        );
        let errors =
            parse_selector_arg(&[Value::Func(crate::entities::func::Func::native(
                "heading",
                crate::compiler::stdlib::native_int,
            ))])
            .unwrap_err();
        assert_eq!(
            Some(errors[0].message.key),
            Some(MessageKey::OnlyElementFunctionsAsSelectors)
        );
    }
}

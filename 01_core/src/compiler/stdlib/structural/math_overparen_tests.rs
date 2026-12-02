//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/structural/math_overparen_tests.md
//! @prompt-hash bc72080a
//! @layer L1
#![cfg(test)]

use super::math::make_math_module;
use crate::compiler::eval::{
    p1442_math_overparen_observation_differs, repr::repr_content, EvalContext,
};
use crate::compiler::introspect::locatable::is_locatable;
use crate::compiler::math::layout::{p1442_boundary_classes, p1442_overparen_lowering};
use crate::contracts::world::World;
use crate::entities::args::Args;
use crate::entities::content::Content;
use crate::entities::elements::math_underover::MathOverparenElem;
use crate::entities::elements::Element;
use crate::entities::file_id::FileId;
use crate::entities::font_book::FontBook;
use crate::entities::math_class::MathClass;
use crate::entities::source::Source;
use crate::entities::source_result::SourceResult;
use crate::entities::value::Value;
use crate::entities::world_types::{
    Bytes, Datetime, FileError, FileResult, Font, Library,
};
use std::num::NonZeroU16;

#[derive(Default)]
struct NullWorld {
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
        id()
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
    fn today(&self, _: Option<crate::entities::duration::Duration>) -> Option<Datetime> {
        None
    }
}

fn id() -> FileId {
    FileId::from_raw(NonZeroU16::new(1442).unwrap())
}

fn overparen_func() -> crate::entities::func::Func {
    let Value::Module(module) = make_math_module() else { panic!("math module") };
    match module.scope().get("overparen") {
        Some(Value::Func(func)) => func.clone(),
        other => panic!("math.overparen callable: {other:?}"),
    }
}

fn call(args: Args) -> SourceResult<Value> {
    overparen_func().native_fn_addr().expect("math.overparen native")(
        &mut EvalContext::new(),
        &args,
        &NullWorld::default(),
        id(),
    )
}

fn content(args: Args) -> Content {
    let Value::Content(content) = call(args).unwrap() else {
        panic!("overparen content")
    };
    assert!(matches!(content, Content::MathOverparen(_)));
    content
}

fn cv(text: &str) -> Value {
    Value::Content(Content::text(text))
}

fn named(mut args: Args, name: &str, value: Value) -> Args {
    args.named.insert(name.into(), value);
    args
}

fn diagnostic(args: Args) -> String {
    crate::entities::source_result::described(&call(args).unwrap_err()[0])
}

#[test]
fn p1442_binding_cast_repr_presenca_e_nesting() {
    assert_eq!(overparen_func().name(), Some("overparen"));
    let omitted = content(Args::positional(vec![cv("x")]));
    assert_eq!(repr_content(&omitted), "overparen(body: [x])");
    let annotated = content(Args::positional(vec![cv("x"), cv("n")]));
    assert_eq!(repr_content(&annotated), "overparen(body: [x], annotation: [n])");
    let explicit_none = content(Args::positional(vec![cv("x"), Value::None]));
    assert_eq!(repr_content(&explicit_none), "overparen(body: [x], annotation: none)");
    assert_ne!(omitted, explicit_none);
    let inner = content(Args::positional(vec![cv("x")]));
    assert_eq!(
        repr_content(&content(Args::positional(vec![Value::Content(inner)]))),
        "overparen(body: overparen(body: [x]))"
    );
}

#[test]
fn p1442_assinatura_falha_fechado() {
    assert_eq!(diagnostic(Args::positional(vec![])), "MissingArgument(body)");
    assert_eq!(
        diagnostic(Args::positional(vec![cv("x"), cv("n"), cv("z")])),
        "UnexpectedArgument"
    );
    assert_eq!(
        diagnostic(named(Args::positional(vec![]), "body", cv("x"))),
        "PositionalNamed(body)"
    );
    assert_eq!(
        diagnostic(named(Args::positional(vec![cv("x")]), "annotation", cv("n"))),
        "UnexpectedNamedArgument(annotation)"
    );
    assert_eq!(
        diagnostic(named(Args::positional(vec![cv("x")]), "foo", Value::None)),
        "UnexpectedNamedArgument(foo)"
    );
    assert_eq!(
        diagnostic(Args::positional(vec![Value::Int(1)])),
        "ExpectedFound(content, integer)"
    );
    assert_eq!(
        diagnostic(Args::positional(vec![cv("x"), Value::Int(1)])),
        "UnexpectedArgument"
    );
}

#[test]
fn p1442_carrier_walker_observation_classe_e_lowering() {
    let elem = MathOverparenElem {
        body: Content::text("x"),
        annotation: Some(Content::text("n")),
        annotation_explicit: true,
    };
    assert_eq!(elem.plain_text(), "n⏜x");
    let mut rewrite = |content: &Content| -> SourceResult<Option<Content>> {
        Ok(matches!(content, Content::Text(_)).then(|| Content::text("y")))
    };
    let Content::MathOverparen(mapped) = elem.map_content(&mut rewrite).unwrap() else {
        panic!("MathOverparen")
    };
    assert_eq!(mapped.body, Content::text("y"));
    assert_eq!(mapped.annotation, Some(Content::text("y")));
    assert!(mapped.annotation_explicit);
    assert!(p1442_math_overparen_observation_differs(
        &elem,
        &MathOverparenElem { annotation_explicit: false, ..elem.clone() },
    ));
    assert_eq!(
        p1442_boundary_classes(&Content::MathOverparen(std::sync::Arc::new(
            elem.clone()
        ))),
        (MathClass::Alphabetic, MathClass::Alphabetic)
    );
    assert!(!is_locatable(&Content::MathOverparen(std::sync::Arc::new(elem.clone()))));

    let lowered = p1442_overparen_lowering(&elem);
    let Content::MathUnderover(outer) = lowered else { panic!("annotation superior") };
    assert_eq!(outer.over, elem.annotation);
    let Content::MathUnderover(inner) = &outer.base else {
        panic!("parêntesis superior")
    };
    assert_eq!(inner.base, elem.body);
    assert_eq!(inner.under, None);
    assert_eq!(inner.over.as_ref().map(Content::plain_text).as_deref(), Some("⏜"));
}

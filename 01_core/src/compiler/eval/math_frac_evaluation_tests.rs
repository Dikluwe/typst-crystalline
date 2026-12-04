//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/eval/math_frac_evaluation_tests.md
//! @prompt-hash 07869bf9
//! @layer L1
#![cfg(test)]
//!
//! Testes independentes de avaliação e observação `math.frac` P1427.

use super::*;
use crate::entities::elements::math_frac::{MathFracElem, MathFracStyle};
use crate::entities::font_book::FontBook;
use crate::entities::world_types::{
    Bytes, Datetime, FileError, FileResult, Font, Library,
};
use std::num::NonZeroU16;

struct TestWorld {
    library: Library,
    book: FontBook,
    source: Source,
}

impl TestWorld {
    fn new(text: &str) -> Self {
        let id = FileId::from_raw(NonZeroU16::new(1).unwrap());
        Self {
            library: Library::new(),
            book: FontBook::new(),
            source: Source::new(id, text.to_string()).expect("valid Source test fixture"),
        }
    }
}

impl World for TestWorld {
    fn library(&self) -> &Library {
        &self.library
    }
    fn book(&self) -> &FontBook {
        &self.book
    }
    fn main(&self) -> FileId {
        self.source.id()
    }
    fn source(&self, _: FileId) -> FileResult<Source> {
        Ok(self.source.clone())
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

fn evaluate(text: &str) -> SourceResult<Module> {
    let world = TestWorld::new(text);
    crate::compiler::eval::tests::eval_for_test(&world, &world.source)
}

fn find_frac(content: &Content) -> Option<&MathFracElem> {
    match content {
        Content::MathFrac(elem) => Some(elem),
        Content::Equation(elem) => find_frac(&elem.body),
        Content::MathDelimited(elem) => find_frac(&elem.body),
        Content::Styled(styled) => find_frac(&styled.body),
        Content::MathSequence(items) | Content::Sequence(items) => {
            items.iter().find_map(find_frac)
        }
        // These variants are outside this fixture observer's allowed paths.
        // Payloads may contain targets; the observer deliberately does not descend.
        Content::Source(_)
        | Content::ShowRecipe(_)
        | Content::Realized(_)
        | Content::Located(_)
        | Content::Empty
        | Content::Text(_)
        | Content::Space
        | Content::SpaceFromNewline
        | Content::Parbreak
        | Content::HtmlElem(_)
        | Content::HtmlFrame(_)
        | Content::Par { .. }
        | Content::Heading(_)
        | Content::Title(_)
        | Content::Strong(_)
        | Content::Emph(_)
        | Content::Raw(_)
        | Content::ListItem(_)
        | Content::EnumItem(_)
        | Content::Link(_)
        | Content::Symbol(_)
        | Content::MathIdent(_)
        | Content::MathText(_)
        | Content::MathAttach(_)
        | Content::MathPrimes(_)
        | Content::MathRoot(_)
        | Content::MathStretch(_)
        | Content::MathLr(_)
        | Content::MathMid(_)
        | Content::MathOverbrace(_)
        | Content::MathUnderbrace(_)
        | Content::MathUnderbracket(_)
        | Content::MathUnderparen(_)
        | Content::MathUndershell(_)
        | Content::MathOverbracket(_)
        | Content::MathOverparen(_)
        | Content::MathOvershell(_)
        | Content::MathAlignPoint(_)
        | Content::Linebreak(_)
        | Content::MathMatrix(_)
        | Content::MathCases(_)
        | Content::MathAccent(_)
        | Content::MathCancel(_)
        | Content::MathUnderline(_)
        | Content::MathOverline(_)
        | Content::MathVec(_)
        | Content::MathClassOverride(_)
        | Content::MathLimitsOverride(_)
        | Content::MathUnderover(_)
        | Content::MathOp(_)
        | Content::MathStyled(_)
        | Content::Label(_)
        | Content::Ref(_)
        | Content::CounterDisplay(_)
        | Content::CounterUpdate(_)
        | Content::Outline(_)
        | Content::OutlineEntry(_)
        | Content::Figure(_)
        | Content::FigureCaption(_)
        | Content::Image(_)
        | Content::Shape(_)
        | Content::Curve(_)
        | Content::Transform(_)
        | Content::Grid(_)
        | Content::GridHeader(_)
        | Content::GridFooter(_)
        | Content::GridCell(_)
        | Content::SetPage(_)
        | Content::PageRun(_)
        | Content::Align(_)
        | Content::Place(_)
        | Content::Flush(_)
        | Content::Divider(_)
        | Content::Terms(_)
        | Content::TermItem(_)
        | Content::Quote(_)
        | Content::Document { .. }
        | Content::Asset { .. }
        | Content::SmartQuote(_)
        | Content::PdfAttach(_)
        | Content::PdfArtifact(_)
        | Content::Underline(_)
        | Content::Strike(_)
        | Content::Overline(_)
        | Content::SmallCaps { .. }
        | Content::Pad(_)
        | Content::Hide(_)
        | Content::HSpace(_)
        | Content::VSpace(_)
        | Content::Pagebreak(_)
        | Content::Colbreak(_)
        | Content::Stack(_)
        | Content::Boxed(_)
        | Content::Block(_)
        | Content::TableCell(_)
        | Content::Bibliography(_)
        | Content::Cite(_)
        | Content::Footnote(_)
        | Content::FootnoteEntry(_)
        | Content::TableHeader(_)
        | Content::TableFooter(_)
        | Content::GridHLine(_)
        | Content::GridVLine(_)
        | Content::TableHLine(_)
        | Content::TableVLine(_)
        | Content::Table(_)
        | Content::Repeat(_)
        | Content::Columns(_)
        | Content::Metadata(_)
        | Content::State(_)
        | Content::StateUpdate(_)
        | Content::StateDisplay(_)
        | Content::CounterDisplayCallback(_)
        | Content::ContextBlock(_)
        | Content::Dynamic(_) => None,
    }
}

fn evaluated_frac(source: &str) -> std::sync::Arc<MathFracElem> {
    let module =
        evaluate(source).unwrap_or_else(|error| panic!("fixture {source:?}: {error:?}"));
    find_frac(module.content().expect("module content"))
        .unwrap_or_else(|| panic!("missing MathFrac in {source:?}"))
        .clone()
        .into()
}

fn frac(style: Option<MathFracStyle>, nb: bool, db: bool, line: bool) -> MathFracElem {
    MathFracElem {
        num: Content::text("a"),
        den: Content::text("b"),
        style,
        num_deparenthesized: nb,
        denom_deparenthesized: db,
        line,
    }
}

#[test]
fn p1427_set_style_valida_e_respeita_precedencia() {
    let cascaded = evaluate("#set math.frac(style: \"horizontal\"); $a/b$").unwrap();
    let stored = find_frac(cascaded.content().unwrap()).unwrap();
    assert_eq!(stored.style, None, "cascade must not rewrite explicitness");

    let explicit = evaluated_frac(
        "#set math.frac(style: \"horizontal\"); #math.frac([a], [b], style: \"vertical\")",
    );
    assert_eq!(explicit.style, Some(MathFracStyle::Vertical));

    for source in
        ["#set math.frac(style: \"diagonal\"); $a/b$", "#set math.frac(style: 1); $a/b$"]
    {
        assert!(evaluate(source).is_err(), "invalid set survived: {source}");
    }
}

#[test]
fn p1427_frac_bare_e_slash_convergem_no_carrier() {
    let bare = evaluated_frac("$frac(a,b)$");
    let slash = evaluated_frac("$a/b$");
    let qualified = evaluated_frac("#math.frac([a], [b])");
    for elem in [&bare, &slash, &qualified] {
        assert_eq!(elem.style, None);
        assert!(!elem.num_deparenthesized && !elem.denom_deparenthesized);
        assert!(elem.line);
    }
    assert_eq!(bare, slash);
    assert_eq!(slash.num.plain_text(), qualified.num.plain_text());
    assert_eq!(slash.den.plain_text(), qualified.den.plain_text());

    for (source, fragment) in [
        ("$frac(a)$", "MissingArgument(denom)"),
        ("$frac(a,b,c)$", "UnexpectedArgument"),
        ("$frac(a,b,foo: 1)$", "UnexpectedNamedArgument(foo)"),
    ] {
        let errors = evaluate(source).unwrap_err();
        assert!(
            errors
                .iter()
                .any(|error| crate::entities::source_result::described(error)
                    .contains(fragment)),
            "{source}: {errors:?}"
        );
    }
}

#[test]
fn p1427_slash_associa_esquerda_e_preserva_parenteses_causais() {
    let chained = evaluated_frac("$a/b/c$");
    assert!(matches!(chained.num, Content::MathFrac(_)));
    assert!(!matches!(chained.den, Content::MathFrac(_)));

    let numerator = evaluated_frac("$(a)/b$");
    assert_eq!(
        (numerator.num_deparenthesized, numerator.denom_deparenthesized),
        (true, false)
    );
    let denominator = evaluated_frac("$a/(b)$");
    assert_eq!(
        (denominator.num_deparenthesized, denominator.denom_deparenthesized),
        (false, true)
    );
    let double = evaluated_frac("$((a))/b$");
    assert!(double.num_deparenthesized);
    assert!(
        double.num.plain_text().contains('('),
        "inner pair must remain: {:?}",
        double.num
    );

    for source in ["$frac((a),b)$", "#math.frac([(a)], [b])"] {
        let elem = evaluated_frac(source);
        assert!(!elem.num_deparenthesized && !elem.denom_deparenthesized, "{source}");
    }
}

#[test]
fn p1427_observation_relation_compara_todos_os_campos() {
    let base = frac(None, false, false, true);
    assert_eq!(base.observation_relation(&base), ObservationRelation::Same);
    for changed in [
        frac(Some(MathFracStyle::Vertical), false, false, true),
        frac(None, true, false, true),
        frac(None, false, true, true),
        frac(None, false, false, false),
    ] {
        assert_eq!(base.observation_relation(&changed), ObservationRelation::Different);
        assert_eq!(changed.observation_relation(&base), ObservationRelation::Different);
    }
}

#[test]
fn v16_b_frac_observer_returns_outer_target_without_descending() {
    let inner = Content::math_frac(Content::text("first"), Content::text("denominator"));
    let outer = Content::math_frac(inner, Content::text("denominator"));
    let Content::MathFrac(expected) = &outer else { panic!("target fixture") };
    let actual = find_frac(&outer).expect("direct target");
    assert!(std::ptr::eq(actual, expected.as_ref()));
}

#[test]
fn v16_b_frac_observer_follows_only_allowed_wrapper_paths() {
    let target = Content::math_frac(Content::text("first"), Content::text("denominator"));
    for wrapped in [
        Content::equation(target.clone(), false),
        Content::styled(target.clone(), Default::default()),
        Content::math_delimited('(', target.clone(), ')'),
        Content::Sequence(vec![target.clone()].into()),
        Content::MathSequence(vec![target.clone()].into()),
        Content::styled(
            Content::math_delimited('(', Content::equation(target.clone(), false), ')'),
            Default::default(),
        ),
    ] {
        assert_eq!(find_frac(&wrapped), find_frac(&target), "{wrapped:?}");
    }
}

#[test]
fn v16_b_frac_observer_preserves_first_match_and_sequence_order() {
    let target = Content::math_frac(Content::text("first"), Content::text("denominator"));
    let later = Content::math_frac(Content::text("later"), Content::text("denominator"));
    assert_ne!(find_frac(&target), find_frac(&later));
    for sequence in [
        Content::Sequence(
            vec![
                Content::strong(later.clone()),
                Content::text("miss"),
                Content::equation(target.clone(), false),
                later.clone(),
            ]
            .into(),
        ),
        Content::MathSequence(
            vec![
                Content::math_styled(None, None, None, later.clone(), None),
                Content::Empty,
                Content::Sequence(vec![target.clone()].into()),
                later.clone(),
            ]
            .into(),
        ),
    ] {
        assert_eq!(find_frac(&sequence), find_frac(&target), "{sequence:?}");
    }
    for reversed in [
        Content::Sequence(vec![later.clone(), target.clone()].into()),
        Content::MathSequence(vec![later.clone(), target].into()),
    ] {
        assert_eq!(find_frac(&reversed), find_frac(&later), "{reversed:?}");
    }
}

#[test]
fn v16_b_frac_observer_stops_at_blocked_wrappers_with_target_decoys() {
    let target = Content::math_frac(Content::text("first"), Content::text("denominator"));
    for blocked in [
        Content::strong(target.clone()),
        Content::math_styled(None, None, None, target.clone(), None),
    ] {
        assert!(find_frac(&blocked).is_none(), "unexpected descent: {blocked:?}");
        let sequence = Content::Sequence(vec![blocked, target.clone()].into());
        assert_eq!(find_frac(&sequence), find_frac(&target));
    }
    for miss in [
        Content::Empty,
        Content::text("not a target"),
        Content::Sequence(vec![].into()),
        Content::MathSequence(vec![].into()),
        Content::equation(Content::text("no target inside"), false),
    ] {
        assert!(find_frac(&miss).is_none(), "{miss:?}");
    }
}

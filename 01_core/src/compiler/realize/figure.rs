//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/realize/figure.md
//! @prompt-hash 2efa1c65
//! @layer L1
//! @updated 2026-10-19

use crate::compiler::eval::{call_dispatch, value_to_display_content, EvalContext};
use crate::compiler::scopes::Scopes;
use crate::entities::args::Args;
use crate::entities::content::{Content, LocatedContent};
use crate::entities::elements::figure::{
    FigureElem, FigureKind, FigurePlacement, FigureSupplement,
};
use crate::entities::engine::Engine;
use crate::entities::func::Func;
use crate::entities::layout_types::PlaceScope;
use crate::entities::source_result::{SourceDiagnostic, SourceResult};
use crate::entities::span::Span;
use crate::entities::style_chain::StyleChain;
use crate::entities::value::Value;
use std::sync::Arc;

/// Detect Figure work in actual emitted output without preparing any occurrence.
pub(in crate::compiler) fn needs_preparation(content: &Content) -> bool {
    let mut found = false;
    content.visit_content_static(&mut |node| {
        if found {
            return false;
        }
        if matches!(node, Content::Figure(_)) {
            found = true;
            return false;
        }
        true
    });
    found
}

pub(in crate::compiler) fn is_figure(mut content: &Content) -> bool {
    loop {
        content = content.source_body();
        if let Content::Located(e) = content {
            content = &e.body;
        } else if let Content::Styled(e) = content {
            content = &e.body;
        } else {
            return matches!(content, Content::Figure(_));
        }
    }
}

/// Whether a transparent occurrence is in the captionless default-product slice.
pub(super) fn is_captionless(mut content: &Content) -> bool {
    loop {
        content = content.source_body();
        if let Content::Located(e) = content {
            content = &e.body;
        } else if let Content::Styled(e) = content {
            content = &e.body;
        } else {
            return matches!(content, Content::Figure(e) if e.caption.is_none() && e.resolved_placement.or(e.placement).unwrap_or(FigurePlacement::InFlow) == FigurePlacement::InFlow);
        }
    }
}

fn resolve_kind(
    figure: &FigureElem,
    styles: &StyleChain,
    span: Span,
) -> SourceResult<FigureKind> {
    super::figure_kind::validate_body(&figure.body)?;
    let explicit = if let Some(kind) = &figure.kind {
        kind.clone()
    } else if let Some(value) = styles.custom("figure.kind") {
        super::figure_kind::kind_from_value(value, span)?
    } else {
        None
    };
    explicit
        .map(Ok)
        .unwrap_or_else(|| super::figure_kind::infer(&figure.body))
}

pub(in crate::compiler) fn preview(
    content: &Content,
    styles: &StyleChain,
) -> SourceResult<Content> {
    if let Content::Source(e) = content {
        return preview(&e.body, styles).map(|c| c.with_source_span(e.span));
    }
    if let Content::Located(e) = content {
        return preview(&e.body, styles).map(|body| {
            Content::Located(Arc::new(LocatedContent { body, location: e.location }))
        });
    }
    if let Content::Figure(e) = content {
        if e.resolved_supplement.is_some() {
            return Ok(content.clone());
        }
        let mut prepared = (**e).clone();
        prepared.resolved_kind = Some(resolve_kind(e, styles, content.source_span())?);
        prepared.resolved_placement =
            Some(resolve_placement(e, styles, content.source_span())?);
        return Ok(Content::Figure(Arc::new(prepared)));
    }
    Ok(content.clone())
}

pub(in crate::compiler) fn supplement_from_value(
    value: &Value,
    span: Span,
) -> SourceResult<FigureSupplement> {
    if matches!(value, Value::Auto) {
        return Ok(FigureSupplement::Auto);
    }
    if matches!(value, Value::None) {
        return Ok(FigureSupplement::None);
    }
    if let Value::Func(function) = value {
        return Ok(FigureSupplement::Func { function: function.clone(), span });
    }
    if let Value::Content(content) = value {
        return Ok(FigureSupplement::Content(content.clone()));
    }
    if let Value::LocatedContent(content, location) = value {
        return Ok(FigureSupplement::Content(Content::Located(Arc::new(
            LocatedContent {
                body: content.content().clone(),
                location: *location,
            },
        ))));
    }
    if let Value::Str(text) = value {
        return Ok(FigureSupplement::Content(Content::text(text.clone())));
    }
    if let Value::Symbol(symbol) = value {
        return Ok(FigureSupplement::Content(Content::text(symbol.value.clone())));
    }
    Err(vec![crate::compiler::stdlib::found_diag(
        span,
        &["content", "function", "none", "auto"],
        value,
    )])
}

fn localizable(kind: &FigureKind) -> Option<&'static str> {
    for (name, function) in [
        ("table", Func::native("table", crate::compiler::stdlib::native_table)),
        ("raw", Func::native("raw", crate::compiler::stdlib::native_raw)),
        ("image", Func::native("image", crate::compiler::stdlib::native_image)),
    ] {
        if *kind == FigureKind::Element(function) {
            return Some(name);
        }
    }
    None
}

pub(in crate::compiler) fn prepare(
    content: &Content,
    ctx: &mut EvalContext,
    engine: &mut Engine<'_>,
) -> SourceResult<Content> {
    if let Content::Source(e) = content {
        return prepare(&e.body, ctx, engine)
            .map(|c| c.with_source_span(e.span))
            .map_err(|mut errors| {
                for error in &mut errors {
                    if error.span.is_detached() {
                        error.span = e.span;
                    }
                }
                errors
            });
    }
    if let Content::Located(e) = content {
        return prepare(&e.body, ctx, engine).map(|body| {
            Content::Located(Arc::new(LocatedContent { body, location: e.location }))
        });
    }
    let Content::Figure(e) = content else {
        return Ok(content.clone());
    };
    if e.resolved_supplement.is_some() {
        return Ok(content.clone());
    }
    let kind = resolve_kind(e, engine.styles, content.source_span())?;
    let supplement = if let Some(supplement) = &e.supplement {
        supplement.clone()
    } else if let Some(value) = engine.styles.custom("figure.supplement") {
        let span = if let Some(Value::Args(origin)) =
            engine.styles.custom("figure.supplement-origin")
        {
            origin.span
        } else if let Value::Func(function) = value {
            function.diagnostic_span()
        } else {
            content.source_span()
        };
        supplement_from_value(value, span)?
    } else {
        FigureSupplement::Auto
    };
    let resolved = match supplement {
        FigureSupplement::None => None,
        FigureSupplement::Content(content) => Some(content),
        FigureSupplement::Auto => {
            if let Some(name) = localizable(&kind) {
                Some(Content::text(
                    crate::compiler::lang::figure_supplement::figure_supplement_for_lang(
                        name,
                        engine.styles.lang().as_ref(),
                    ),
                ))
            } else if engine
                .styles
                .custom("figure.numbering")
                .is_none_or(|value| !matches!(value, Value::None))
            {
                return Err(vec![SourceDiagnostic::error(content.source_span(), crate::entities::source_result::Message::new(crate::entities::source_result::MessageKey::FigureSupplementRequired, vec![]))]);
            } else {
                Some(Content::Empty)
            }
        }
        FigureSupplement::Func { function, span } => {
            let target = super::figure_kind::find(&e.body, &kind)?
                .unwrap_or_else(|| e.body.clone());
            let previous_context = std::mem::replace(&mut ctx.in_context, true);
            let previous_location = ctx.current_location.take();
            let previous_defer = std::mem::replace(&mut ctx.defer_show_rules, true);
            let mut scopes = Scopes::new(None);
            let mut args = Args::positional(vec![Value::Content(target)]);
            args.span = span;
            let result =
                call_dispatch::apply_func(function, args, &mut scopes, ctx, engine);
            ctx.defer_show_rules = previous_defer;
            ctx.in_context = previous_context;
            ctx.current_location = previous_location;
            Some(value_to_display_content(result?).unwrap_or(Content::Empty))
        }
    };
    let mut prepared = (**e).clone();
    prepared.resolved_kind = Some(kind);
    prepared.resolved_placement =
        Some(resolve_placement(e, engine.styles, content.source_span())?);
    prepared.resolved_supplement = Some(resolved);
    Ok(Content::Figure(Arc::new(prepared)))
}

/// Realize only the children emitted by the current Figure caption path.
fn centred(body: &Content, product: Content) -> Content {
    let mut listed = false;
    body.visit_content_static(&mut |node| {
        listed |= super::lists::item_kind(node).is_some();
        !listed
    });
    if listed {
        return product;
    }
    Content::Align(Arc::new(crate::entities::elements::align::AlignElem {
        alignment: crate::entities::layout_types::Align2D {
            h: Some(crate::entities::layout_types::HAlign::Center),
            v: None,
        },
        body: product,
    }))
}

pub(super) fn realize_children(
    figure: &FigureElem,
    ctx: &mut EvalContext,
    engine: &mut Engine<'_>,
) -> SourceResult<Content> {
    if figure.caption.is_none()
        && figure
            .resolved_placement
            .or(figure.placement)
            .unwrap_or(FigurePlacement::InFlow)
            == FigurePlacement::InFlow
        && ctx.target == crate::compiler::eval::EvalTarget::Paged
    {
        let joined = crate::compiler::eval::operators::join(
            Value::Content(figure.body.clone()),
            Value::Content(Content::Parbreak),
        )
        .map_err(|message| {
            crate::compiler::stdlib::message_diags(figure.body.source_span(), message)
        })?;
        let Value::Content(body) = joined else {
            unreachable!("joining two Content values returns Content");
        };
        let mut args = Args::positional(vec![Value::Content(body)]);
        args.named.insert("breakable".into(), Value::Bool(false));
        let Value::Content(block) = crate::compiler::stdlib::native_block(
            ctx,
            &args,
            engine.world,
            engine.current_file,
        )?
        else {
            unreachable!("the native Block constructor returns Content");
        };
        // The actual Block root must see ordinary recipes before any child.
        let product = super::recipes::realize(&block, ctx, engine)?;
        return Ok(centred(&figure.body, product));
    }
    let mut rebuilt = figure.clone();
    rebuilt.body = super::recipes::realize(&figure.body, ctx, engine)?;
    if figure.caption.is_some()
        && matches!(engine.styles.custom("figure.numbering"), None | Some(Value::Str(_)))
    {
        if let Some(Some(supplement)) = &figure.resolved_supplement {
            rebuilt.resolved_supplement =
                Some(Some(super::context_occurrences::with_template(ctx, |ctx| {
                    super::recipes::realize(supplement, ctx, engine)
                })?));
        }
    } else {
        // The prepared original retains the raw template for reflection/Refs.
        // Actual-view generic maps must not discover a dormant supplement.
        rebuilt.resolved_supplement = Some(None);
    }
    rebuilt.caption = figure
        .caption
        .as_ref()
        .map(|caption| super::recipes::realize(caption, ctx, engine))
        .transpose()?;
    Ok(Content::Figure(Arc::new(rebuilt)))
}

pub(in crate::compiler) fn placement_from_value(
    value: &Value,
    span: Span,
) -> SourceResult<FigurePlacement> {
    use crate::entities::layout_types::{Align2D, VAlign};
    match value {
        Value::None => Ok(FigurePlacement::InFlow),
        Value::Auto => Ok(FigurePlacement::Auto),
        Value::Align(Align2D { h: None, v: Some(VAlign::Top) }) => {
            Ok(FigurePlacement::Top)
        }
        Value::Align(Align2D { h: None, v: Some(VAlign::Bottom) }) => {
            Ok(FigurePlacement::Bottom)
        }
        Value::Align(Align2D { h: None, v: Some(VAlign::Horizon) }) => {
            Err(vec![SourceDiagnostic::error(span, crate::entities::source_result::Message::new(crate::entities::source_result::MessageKey::FigureFloatPlacementVertical, vec![]))])
        }
        Value::Align(_) => Err(vec![SourceDiagnostic::error(
            span,
            crate::entities::source_result::Message::new(
                crate::entities::source_result::MessageKey::ExpectedTopHorizonBottomFound,
                vec![crate::entities::source_result::MessageArg::Repr(crate::compiler::eval::repr::repr_value(value))],
            ),
        )]),
        other => Err(vec![crate::compiler::stdlib::found_diag(
            span,
            &["alignment", "auto", "none"],
            other,
        )]),
    }
}

/// The fields of a prepared Figure occurrence, as its show rules and queries see them.
pub(in crate::compiler) fn synthesized_fields(
    figure: &FigureElem,
    styles: &StyleChain,
    label: Option<&crate::entities::label::Label>,
) -> Option<indexmap::IndexMap<ecow::EcoString, Value, rustc_hash::FxBuildHasher>> {
    use crate::entities::elements::figure_caption::{
        CaptionSynthesis, FigureCaptionElem,
    };
    use crate::entities::elements::Element;
    let kind = figure.resolved_kind.as_ref()?;
    let kind_value = figure.get_field("kind")?;
    let supplement = figure.get_field("supplement").unwrap_or(Value::Auto);
    let numbering = styles
        .custom("figure.numbering")
        .cloned()
        .unwrap_or(Value::Str("1".into()));
    let counter = Value::Counter(crate::entities::counter::Counter {
        key: crate::compiler::introspect::figure_counters::figure_counter_key(kind),
    });
    let placement = figure
        .get_field("placement")
        .or_else(|| styles.custom("figure.placement").cloned())
        .unwrap_or(Value::None);
    let caption = figure.caption.as_ref().map_or(Value::None, |body| {
        Value::Content(Content::FigureCaption(Arc::new(FigureCaptionElem {
            position: None,
            separator: None,
            body: body.clone(),
            synthesized: Some(Arc::new(CaptionSynthesis {
                figure_kind: kind.clone(),
                kind: kind_value.clone(),
                supplement: supplement.clone(),
                numbering: numbering.clone(),
                counter: counter.clone(),
            })),
        })))
    });
    let mut fields = indexmap::IndexMap::default();
    fields.insert("body".into(), Value::Content(figure.body.clone()));
    fields.insert(
        "alt".into(),
        styles.custom("figure.alt").cloned().unwrap_or(Value::None),
    );
    fields.insert("placement".into(), placement);
    fields.insert(
        "scope".into(),
        styles
            .custom("figure.scope")
            .cloned()
            .unwrap_or(Value::Str("column".into())),
    );
    fields.insert("caption".into(), caption);
    fields.insert("kind".into(), kind_value);
    fields.insert("supplement".into(), supplement);
    fields.insert("numbering".into(), numbering);
    fields.insert(
        "gap".into(),
        styles
            .custom("figure.gap")
            .cloned()
            .unwrap_or(Value::Length(crate::entities::layout_types::Length::em(0.65))),
    );
    fields.insert(
        "outlined".into(),
        styles.custom("figure.outlined").cloned().unwrap_or(Value::Bool(true)),
    );
    fields.insert("counter".into(), counter);
    if let Some(label) = label {
        fields.insert("label".into(), Value::Label(label.clone()));
    }
    Some(fields)
}

pub(in crate::compiler) fn scope_from_value(
    value: &Value,
    span: Span,
) -> SourceResult<PlaceScope> {
    let accepted = ["\"column\"", "\"parent\""];
    let Value::Str(scope) = value else {
        return Err(crate::compiler::stdlib::found_diags(span, &accepted, value));
    };
    if scope.as_str() == "column" {
        Ok(PlaceScope::Column)
    } else if scope.as_str() == "parent" {
        Ok(PlaceScope::Parent)
    } else {
        Err(vec![crate::compiler::stdlib::expected_diag(span, &accepted)])
    }
}

fn resolve_placement(
    figure: &FigureElem,
    styles: &StyleChain,
    span: Span,
) -> SourceResult<FigurePlacement> {
    let placement = match figure.placement {
        Some(placement) => placement,
        None => styles
            .custom("figure.placement")
            .map(|v| placement_from_value(v, span))
            .transpose()?
            .unwrap_or(FigurePlacement::InFlow),
    };
    let parent = styles
        .custom("figure.scope")
        .map(|value| scope_from_value(value, span))
        .transpose()?
        == Some(PlaceScope::Parent);
    if parent && placement == FigurePlacement::InFlow {
        use crate::entities::source_result::{Message, MessageKey};
        return Err(vec![SourceDiagnostic::error(
            span,
            Message::new(MessageKey::FigureParentNeedsFloat, vec![]),
        )
        .with_hint(Message::new(MessageKey::TryFigureFloat, vec![]))]);
    }
    Ok(placement)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn raw_figure() -> Content {
        Content::Figure(Arc::new(FigureElem {
            placement: None,
            resolved_placement: None,
            body: Content::raw("body", None, false),
            caption: None,
            kind: None,
            resolved_kind: None,
            supplement: None,
            resolved_supplement: None,
        }))
    }
    #[test]
    fn parent_scope_requires_a_floating_figure() {
        use crate::entities::source_result::described;
        let parent = StyleChain::default_chain()
            .push_custom("figure.scope", Value::Str("parent".into()));
        let errors = preview(&raw_figure(), &parent).unwrap_err();
        assert_eq!(described(&errors[0]), "FigureParentNeedsFloat");
        assert_eq!(
            errors[0].hints[0].key,
            crate::entities::source_result::MessageKey::TryFigureFloat
        );
        let floating = parent.push_custom("figure.placement", Value::Auto);
        assert!(preview(&raw_figure(), &floating).is_ok());
        let column = StyleChain::default_chain()
            .push_custom("figure.scope", Value::Str("column".into()));
        assert!(preview(&raw_figure(), &column).is_ok());
    }

    fn kind(content: &Content) -> &FigureKind {
        let Content::Figure(e) = content else { panic!("not a Figure") };
        e.resolved_kind.as_ref().unwrap()
    }

    #[test]
    fn figure_supplement_located_cast_retains_prepared_alias_identity() {
        let mut locator = crate::entities::locator::Locator::new();
        let location = locator.next();
        let prepared = preview(&raw_figure(), &StyleChain::default_chain()).unwrap();
        let snapshot =
            crate::entities::value::IntrospectedContent::new(prepared.clone(), None);
        let converted = supplement_from_value(
            &Value::LocatedContent(snapshot, location),
            Span::detached(),
        )
        .unwrap();
        let FigureSupplement::Content(Content::Located(alias)) = converted else {
            panic!("lost query alias");
        };
        assert_eq!(alias.location, location);
        assert_eq!(alias.body, prepared);
    }

    #[test]
    fn figure_kind_preview_distinguishes_omitted_auto_and_explicit_style_precedence() {
        let unprepared = raw_figure();
        let chain = StyleChain::default_chain().push_custom(
            "figure.kind",
            Value::Func(Func::native("table", crate::compiler::stdlib::native_table)),
        );
        assert_eq!(
            *kind(&preview(&unprepared, &chain).unwrap()),
            FigureKind::Element(Func::native(
                "table",
                crate::compiler::stdlib::native_table
            ))
        );
        let e = if let Content::Figure(e) = &unprepared { e } else { unreachable!() };
        assert!(e.resolved_kind.is_none());
        assert!(e.resolved_supplement.is_none());
        let mut explicit = (**e).clone();
        explicit.kind = Some(None);
        assert_eq!(
            *kind(&preview(&Content::Figure(Arc::new(explicit)), &chain).unwrap()),
            FigureKind::Element(Func::native("raw", crate::compiler::stdlib::native_raw))
        );
        let second = StyleChain::default_chain()
            .push_custom("figure.kind", Value::Str("custom".into()));
        assert_eq!(
            *kind(&preview(&unprepared, &second).unwrap()),
            FigureKind::Name("custom".into())
        );
    }

    #[test]
    fn figure_kind_preview_has_no_supplement_callback_and_preserves_prepared_alias() {
        let Content::Figure(e) = raw_figure() else { unreachable!() };
        let mut figure = (*e).clone();
        figure.supplement = Some(FigureSupplement::Func {
            function: Func::native("panic", |_, _, _, _| {
                panic!("preview executed supplement")
            }),
            span: Span::detached(),
        });
        let previewed = preview(
            &Content::Figure(Arc::new(figure.clone())),
            &StyleChain::default_chain(),
        )
        .unwrap();
        let Content::Figure(previewed) = previewed else { unreachable!() };
        assert!(previewed.resolved_supplement.is_none());
        figure.resolved_kind = Some(FigureKind::Name("retained".into()));
        figure.resolved_supplement = Some(None);
        let prepared = Content::Figure(Arc::new(figure));
        assert_eq!(
            *kind(&preview(&prepared, &StyleChain::default_chain()).unwrap()),
            FigureKind::Name("retained".into())
        );
    }

    #[test]
    fn figure_kind_localization_is_nominal_and_pointer_based() {
        assert_eq!(
            localizable(&FigureKind::Element(Func::native(
                "alias",
                crate::compiler::stdlib::native_table
            ))),
            Some("table")
        );
        assert_eq!(localizable(&FigureKind::Name("table".into())), None);
        assert_eq!(
            localizable(&FigureKind::Element(Func::native(
                "table",
                crate::compiler::stdlib::native_heading
            ))),
            None
        );
    }
}

#[cfg(test)]
mod nested_supplement_tests {
    use super::*;
    use crate::contracts::world::World;
    use crate::entities::{
        font_book::FontBook,
        source::Source,
        world_types::{
            Bytes, Datetime, FileError, FileResult, Font, Library, Route, Routines, Sink,
            Traced,
        },
    };
    use comemo::Track;

    struct TestWorld {
        source: Source,
        library: Library,
        book: FontBook,
    }
    impl World for TestWorld {
        fn library(&self) -> &Library {
            &self.library
        }
        fn book(&self) -> &FontBook {
            &self.book
        }
        fn main(&self) -> crate::entities::file_id::FileId {
            self.source.id()
        }
        fn source(&self, _: crate::entities::file_id::FileId) -> FileResult<Source> {
            Ok(self.source.clone())
        }
        fn file(&self, _: crate::entities::file_id::FileId) -> FileResult<Bytes> {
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
    fn evaluate(source: &str) -> SourceResult<Content> {
        let world = TestWorld {
            source: Source::detached(source).expect("valid Source test fixture"),
            library: Library::new(),
            book: FontBook::new(),
        };
        let routines = Routines::new();
        let traced = Traced::default();
        let mut sink = Sink::new();
        let route = Route::root();
        crate::compiler::eval::eval(
            &routines,
            &world,
            traced.track(),
            sink.track_mut(),
            route.track(),
            &world.source,
            &crate::entities::element_registry::ElementRegistry::new(),
        )
        .map(|module| module.content().cloned().unwrap_or(Content::Empty))
    }

    #[test]
    fn figure_reference_supplement_defers_selected_child_to_context_phase() {
        let source = "#figure([OUTER],supplement:figure([INNER],kind:table,caption:[INNER-CAP],supplement:it=>panic(\"INNER_PREPARATION\"))) <outer>\n@outer";
        let content =
            evaluate(source).expect("initial eval does not run selected Ref child");
        let mut producers = 0;
        content.visit_content_static(&mut |node| {
            if matches!(node, Content::ContextBlock(_)) {
                producers += 1;
            }
            true
        });
        assert_eq!(producers, 1, "the actual Ref is a deferred producer");
        use crate::entities::{
            element_kind::ElementKind, introspector::Introspector, selector::Selector,
        };
        let intr = crate::compiler::introspect::introspect_with_introspector(&content);
        assert!(
            intr.query(&Selector::Kind(ElementKind::ContextBlock)).is_empty(),
            "internal reference producer is not a source Context object"
        );
    }

    #[test]
    fn figure_show_callback_none_hides_matching_body_and_keeps_other_caption() {
        let content = evaluate(
            "#show figure: it => if it.body == [H] {none} else {it}\n\
             #figure([H],kind:raw)\n\
             #figure([V],kind:raw,caption:[CAP])",
        )
        .expect("None is an empty show replacement");
        assert_eq!(content.plain_text().split_whitespace().collect::<String>(), "VCAP");
        let displayed = evaluate("#show figure: it => 42\n#figure([H])")
            .expect("any returned value is displayed");
        assert_eq!(displayed.plain_text().trim(), "42");
    }

    #[test]
    fn figure_kind_nested_supplement_prepares_only_when_caption_emits_it() {
        let inner="figure([INNER],kind:table,caption:[INNER-CAP],supplement:it=>panic(\"INNER_PREPARATION\"))";
        for supplement in [inner.to_string(), format!("it=>{inner}")] {
            for (name,body,expected_error) in [
                ("caption",format!("#figure([OUTER],caption:[OUTER-CAP],supplement:{supplement})"),true),
                ("no-caption",format!("#figure([OUTER],supplement:{supplement})"),false),
                ("numbering-none",format!("#figure([OUTER],numbering:none,caption:[OUTER-CAP],supplement:{supplement})"),false),
                ("unused",format!("#let unused=figure([OUTER],caption:[OUTER-CAP],supplement:{supplement})\n[VISIBLE]"),false),
                ("own-hidden",format!("#show figure:none\n#figure([OUTER],caption:[OUTER-CAP],supplement:{supplement})"),false),
                ("parent-hidden",format!("#show block:none\n#block(figure([OUTER],caption:[OUTER-CAP],supplement:{supplement}))"),false),
            ] {
                let source=format!("#show figure:it=>it\n{body}");
                let result=evaluate(&source);
                if expected_error {
                    let errors=result.expect_err(name);
                    assert!(errors.iter().any(|error|crate::entities::source_result::described(error).contains("INNER_PREPARATION")),"{name}: {errors:?}");
                } else { assert!(result.is_ok(),"{name}: {result:?}"); }
            }
        }
    }

    #[test]
    fn a_figure_without_caption_centres_its_body() {
        for (source, centred) in [("#figure([abc])", true), ("#figure[- a]", false)] {
            let content = evaluate(source).unwrap();
            let mut found = false;
            content.visit_content_static(&mut |node| {
                found |= matches!(node, Content::Align(_));
                true
            });
            assert_eq!(found, centred, "{source}");
        }
    }
}

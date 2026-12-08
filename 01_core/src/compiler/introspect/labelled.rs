//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/introspect/labelled.md
//! @prompt-hash 262b2f31
//! @layer L1
//! @updated 2026-08-18
//!
//! Atomização (ADR-0109, P383): a lógica de introspeção por-elemento de
//! `Label` (`compute_labelled` e braço completo do walk) vive neste arquivo
//! da unidade, na camada de introspecção. O match no tronco delega
//! estaticamente, preservando Location, recursão e ordem das tags.
//! **P1018** — chaves de counter migradas para `CounterKey`.

use crate::compiler::lang::heading_supplement_for_lang;
use crate::entities::content::Content;
use crate::entities::counter::CounterKey;
use crate::entities::element_info::ElementInfo;
use crate::entities::element_kind::ElementKind;
use crate::entities::element_payload::ElementPayload;
use crate::entities::elements::label::LabelElem;
use crate::entities::introspector::Introspector;
use crate::entities::introspector::TagIntrospector;
use crate::entities::label::Label;
use crate::entities::location::Location;
use crate::entities::locator::Locator;
use crate::entities::selector::Selector;
use crate::entities::tag::Tag;

use super::{classify_unreferencable_body, populate_intr_from_tag_start};

/// Computa `(resolved_text, figure_number)` para uma `Label` apontando a um
/// `target` locatável (Heading/Equation/Figure), via o `Introspector`
/// location-aware. Função pura — sem mutação. (ADR-0069/P195D/P191C.)
pub(super) fn compute_labelled<I: Introspector>(
    intr: &I,
    location: Location,
    target: &Content,
    lang: Option<&crate::entities::lang::Lang>,
) -> (Option<String>, Option<usize>) {
    match target {
        Content::Source(e) => compute_labelled(intr, location, &e.body, lang),
        Content::Heading(_) => {
            let heading_key = CounterKey::Selector(Selector::Kind(ElementKind::Heading));
            let supp = heading_supplement_for_lang(lang);
            (
                intr.formatted_counter_at(&heading_key, location)
                    .map(|n| format!("{} {}", supp, n)),
                None,
            )
        }
        Content::Equation(e) if e.block => {
            let equation_key =
                CounterKey::Selector(Selector::Kind(ElementKind::Equation));
            let n = intr.flat_counter_at(&equation_key, location).unwrap_or(0);
            if n > 0 {
                (Some(format!("Equação ({})", n)), None)
            } else {
                (None, None)
            }
        }
        Content::Figure(e) => {
            if e.resolved_kind.is_some() {
                return (None, None);
            }
            let kind_key = match e.kind.as_ref().and_then(|kind| kind.as_ref()) {
                Some(crate::entities::elements::figure::FigureKind::Name(name)) => {
                    name.as_str()
                }
                Some(crate::entities::elements::figure::FigureKind::Element(_))
                | None => "image",
            };
            let counter_key = CounterKey::Str(format!("figure:{kind_key}").into());
            let n = intr.flat_counter_at(&counter_key, location).unwrap_or(0);
            if n > 0 {
                let supplement =
                    crate::compiler::lang::figure_supplement::figure_supplement_for_lang(
                        kind_key, lang,
                    );
                (Some(format!("{supplement} {n}")), Some(n))
            } else {
                (Some(String::new()), None)
            }
        }
        Content::ShowRecipe(..)
        | Content::Realized(..)
        | Content::Located(..)
        | Content::Empty
        | Content::Text(..)
        | Content::Space
        | Content::SpaceFromNewline
        | Content::Parbreak
        | Content::Sequence(..)
        | Content::HtmlElem(..)
        | Content::HtmlFrame(..)
        | Content::Par { .. }
        | Content::Title(..)
        | Content::Strong(..)
        | Content::Emph(..)
        | Content::Raw(..)
        | Content::ListItem(..)
        | Content::EnumItem(..)
        | Content::Link(..)
        | Content::Equation(..)
        | Content::MathSequence(..)
        | Content::Symbol(..)
        | Content::MathIdent(..)
        | Content::MathText(..)
        | Content::MathFrac(..)
        | Content::MathAttach(..)
        | Content::MathPrimes(..)
        | Content::MathRoot(..)
        | Content::MathStretch(..)
        | Content::MathDelimited(..)
        | Content::MathLr(..)
        | Content::MathMid(..)
        | Content::MathOverbrace(..)
        | Content::MathUnderbrace(..)
        | Content::MathUnderbracket(..)
        | Content::MathUnderparen(..)
        | Content::MathUndershell(..)
        | Content::MathOverbracket(..)
        | Content::MathOverparen(..)
        | Content::MathOvershell(..)
        | Content::MathAlignPoint(..)
        | Content::Linebreak(..)
        | Content::MathMatrix(..)
        | Content::MathCases(..)
        | Content::MathAccent(..)
        | Content::MathCancel(..)
        | Content::MathUnderline(..)
        | Content::MathOverline(..)
        | Content::MathVec(..)
        | Content::MathClassOverride(..)
        | Content::MathLimitsOverride(..)
        | Content::MathUnderover(..)
        | Content::MathOp(..)
        | Content::MathStyled(..)
        | Content::Label(..)
        | Content::Ref(..)
        | Content::CounterDisplay(..)
        | Content::CounterUpdate(..)
        | Content::Outline(..)
        | Content::OutlineEntry(..)
        | Content::FigureCaption(..)
        | Content::Image(..)
        | Content::Shape(..)
        | Content::Curve(..)
        | Content::Transform(..)
        | Content::Grid(..)
        | Content::GridHeader(..)
        | Content::GridFooter(..)
        | Content::GridCell(..)
        | Content::SetPage(..)
        | Content::PageRun(..)
        | Content::Align(..)
        | Content::Place(..)
        | Content::Flush(..)
        | Content::Styled(..)
        | Content::Divider(..)
        | Content::Terms(..)
        | Content::TermItem(..)
        | Content::Quote(..)
        | Content::Document { .. }
        | Content::Asset { .. }
        | Content::SmartQuote(..)
        | Content::PdfAttach(..)
        | Content::PdfArtifact(..)
        | Content::Underline(..)
        | Content::Strike(..)
        | Content::Overline(..)
        | Content::SmallCaps { .. }
        | Content::Pad(..)
        | Content::Hide(..)
        | Content::HSpace(..)
        | Content::VSpace(..)
        | Content::Pagebreak(..)
        | Content::Colbreak(..)
        | Content::Stack(..)
        | Content::Boxed(..)
        | Content::Block(..)
        | Content::TableCell(..)
        | Content::Bibliography(..)
        | Content::Cite(..)
        | Content::Footnote(..)
        | Content::FootnoteEntry(..)
        | Content::TableHeader(..)
        | Content::TableFooter(..)
        | Content::GridHLine(..)
        | Content::GridVLine(..)
        | Content::TableHLine(..)
        | Content::TableVLine(..)
        | Content::Table(..)
        | Content::Repeat(..)
        | Content::Columns(..)
        | Content::Metadata(..)
        | Content::State(..)
        | Content::StateUpdate(..)
        | Content::StateDisplay(..)
        | Content::CounterDisplayCallback(..)
        | Content::ContextBlock(..)
        | Content::Dynamic(..) => (None, None), // neutro: N16[γ] — Content sem suporte de labelling retorna (None, None) (conservador: novos nós rotuláveis exigirão arm)
    }
}

pub(super) fn located_reference_original(
    content: &Content,
) -> Option<(&Content, Location)> {
    let mut current = content;
    let mut location = None;
    loop {
        if let Content::Source(source) = current {
            current = &source.body;
        } else if let Content::Located(located) = current {
            location = Some(located.location);
            current = &located.body;
        } else if let Content::Realized(realized) = current {
            current = &realized.original;
        } else if let Content::Styled(styled) = current {
            current = &styled.body;
        } else if let Content::ShowRecipe(recipe) = current {
            current = &recipe.body;
        } else {
            break;
        }
    }
    if matches!(current, Content::Ref(_)) {
        location.map(|location| (current, location))
    } else {
        None
    }
}

/// Locatable elements parity (2026-12-04): an occurrence located only by its
/// native identity (raw, link, quote, strong, ...) has no reference form.
fn native_occurrence(intr: &TagIntrospector, location: Location) -> bool {
    intr.elements.get(&location).is_some_and(|entry| {
        matches!(
            crate::compiler::introspect::extract_payload::extract_payload(
                entry.content()
            ),
            Some(ElementPayload::NativeElement)
        )
    })
}

/// Percorre o alvo de Label e publica os registros derivados quando aplicáveis.
pub(super) fn walk_label(
    e: &LabelElem,
    locator: &mut Locator,
    tags: &mut Vec<Tag>,
    intr: &mut TagIntrospector,
    auto_label_counter: &mut usize,
    environment: super::walk::TraversalEnvironment<'_>,
    own_location: Option<Location>,
) {
    let lang = environment.lang;
    let chain = environment.chain;
    if own_location.is_some() {
        intr.unreferencable_labels
            .entry(Label(e.name.to_string()))
            .or_insert_with(|| classify_unreferencable_body(&e.body));
        super::walk::walk_at(
            &e.body,
            locator,
            tags,
            intr,
            auto_label_counter,
            lang,
            chain,
            None,
            None,
            super::walk::RootVisit::Full,
            environment.math,
        );
        return;
    }
    if environment.math && super::walk::is_equation_root(&e.body) {
        super::walk::walk_at(
            &e.body,
            locator,
            tags,
            intr,
            auto_label_counter,
            lang,
            chain,
            None,
            None,
            super::walk::RootVisit::Full,
            true,
        );
        return;
    }

    let label = Label(e.name.to_string());
    if let Some((reference, location)) = located_reference_original(&e.body) {
        let first = intr.labels.lookup(&label).is_none();
        intr.labels.add(label.clone(), location);
        intr.elements.entry(location).or_insert_with(|| {
            crate::entities::value::IntrospectedContent::new(reference.clone(), None)
        });
        intr.counters.observe_location(location);
        intr.state.observe_location(location);
        if first {
            intr.unreferencable_labels
                .insert(label, crate::entities::label_kind::UnreferencableKind::Other);
        }
        super::walk::walk_at(
            &e.body,
            locator,
            tags,
            intr,
            auto_label_counter,
            lang,
            chain,
            None,
            None,
            super::walk::RootVisit::Full,
            environment.math,
        );
        return;
    }
    if e.auto {
        // P464: Label auto-gerado (ex-sintaxe `<label>`). Mantém
        // comportamento legado de `Content::Labelled`: emite Tag
        // pós-recursão com texto resolvido / número de figura.
        let target = &e.body;
        let target_lang = chain.lang();
        let tags_len_before = tags.len();
        super::walk::walk_at(
            target,
            locator,
            tags,
            intr,
            auto_label_counter,
            lang,
            chain,
            Some(&label),
            None,
            super::walk::RootVisit::Full,
            environment.math,
        );
        // P788: o `label_to_counter_key.remove(&label)` que aqui
        // existia forçava o caminho legacy — removido (precedência
        // numérica; legacy fica como fallback).

        let target_loc = tags[tags_len_before..].iter().find_map(|t| {
            if let Tag::Start(l, _) = t {
                Some(*l)
            } else {
                None
            }
        });

        let (resolved_text, figure_number) = match target_loc {
            Some(loc) => {
                compute_labelled(&*intr, loc, target, target_lang.as_ref().or(lang))
            }
            None => (None, None),
        };

        let _ = figure_number;

        if resolved_text.is_some() || figure_number.is_some() {
            if let Some(loc) = target_loc {
                let info = ElementInfo::new(ElementPayload::Labelled {
                    label,
                    resolved_text,
                    figure_number,
                });
                populate_intr_from_tag_start(intr, &info, loc);
                tags.push(Tag::Start(loc, Box::new(info)));
                tags.push(Tag::End(loc, 0));
            }
        } else if target_loc.is_none_or(|loc| native_occurrence(intr, loc)) {
            // P856 — label auto anexado a conteúdo não locatable
            // (texto, raw, etc.). O target não emitiu Tag, logo o
            // populate não teve oportunidade de registar a label.
            // Locatable elements parity (2026-12-04): a located element
            // without a reference form (raw, link, quote, ...) is just as
            // unreferencable.
            let kind = classify_unreferencable_body(target);
            intr.unreferencable_labels.insert(label, kind);
        }
    } else {
        // P460/P464: Label criado pelo utilizador. Propaga a label
        // para o body, permitindo que Ref resolva labels em
        // headings/figures/equations. Não emite Tag próprio quando
        // o body não é locatable — o destino PDF ainda é gerado pelo
        // layout independentemente.
        let known_before = intr.label_to_counter_key.contains_key(&label)
            || intr.figure_label_numbers.contains_key(&label)
            || intr.resolved_labels.get(&label).is_some()
            || intr.labels.lookup(&label).is_some()
            || intr.unreferencable_labels.contains_key(&label);
        super::walk::walk_at(
            &e.body,
            locator,
            tags,
            intr,
            auto_label_counter,
            lang,
            chain,
            Some(&label),
            None,
            super::walk::RootVisit::Full,
            environment.math,
        );
        let known_after = intr.label_to_counter_key.contains_key(&label)
            || intr.figure_label_numbers.contains_key(&label)
            || intr.resolved_labels.get(&label).is_some()
            || intr.labels.lookup(&label).is_some()
            || intr.unreferencable_labels.contains_key(&label);
        // P856 — se o body não registou a label em nenhum caminho
        // referenciável, regista-a como não referenciável.
        let native = !known_before
            && intr
                .labels
                .lookup(&label)
                .is_some_and(|loc| native_occurrence(intr, loc))
            && !intr.unreferencable_labels.contains_key(&label);
        if (!known_before && !known_after) || native {
            let kind = classify_unreferencable_body(&e.body);
            intr.unreferencable_labels.insert(label, kind);
        }
    }
}

#[cfg(test)]
mod carrier_regressions {
    use super::*;
    use crate::entities::lang::Lang;
    use crate::entities::{
        content::SourceContent, counter_update::CounterUpdate,
        elements::equation::EquationElem, file_id::FileId, span::Span, style::Styles,
    };
    use std::sync::Arc;
    #[test]
    fn introspection_carriers_source_keeps_label_projection_and_limits() {
        let mut intr = TagIntrospector::empty();
        let location = Locator::new().next();
        intr.counters.apply_hierarchical_at(
            CounterKey::Selector(Selector::Kind(ElementKind::Heading)),
            1,
            location,
        );
        intr.counters.apply_at(
            CounterKey::Selector(Selector::Kind(ElementKind::Equation)),
            CounterUpdate::step(),
            location,
        );
        intr.counters.apply_at(
            CounterKey::Str("figure:image".into()),
            CounterUpdate::step(),
            location,
        );
        let span = Span::from_range(
            FileId::from_raw(std::num::NonZeroU16::new(7).unwrap()),
            0..1,
        );
        let wrap = |body| Content::Source(Arc::new(SourceContent { body, span }));
        let lang: Lang = "pt".parse().unwrap();
        let targets = [
            Content::heading(1, Content::text("H")),
            Content::Equation(Arc::new(EquationElem::new(Content::text("x"), true))),
            Content::figure(
                Content::text("F"),
                Some(Content::text("caption")),
                None,
                None,
            ),
        ];
        let mut differences = Vec::new();
        for target in targets {
            let expected = compute_labelled(&intr, location, &target, Some(&lang));
            assert!(expected.0.is_some(), "direct target should resolve: {target:?}");
            let observed =
                compute_labelled(&intr, location, &wrap(target.clone()), Some(&lang));
            if observed != expected {
                differences.push(format!("{target:?}: {expected:?} != {observed:?}"));
            }
        }
        assert!(differences.is_empty(), "{}", differences.join("\n"));
        for target in [
            Content::text("x"),
            Content::styled(Content::heading(1, Content::text("H")), Styles::new()),
        ] {
            assert_eq!(compute_labelled(&intr, location, &target, None), (None, None));
            assert_eq!(
                compute_labelled(&intr, location, &wrap(target), None),
                (None, None)
            );
        }
    }
}

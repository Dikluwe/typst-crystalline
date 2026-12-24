//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/layout/references.md
//! @prompt-hash 90813be1
//! @layer L1
//! @updated 2026-09-18

use crate::{
    compiler::lang::{
        figure_supplement::figure_supplement_for_lang, heading_supplement_for_lang,
    },
    entities::{
        content::Content,
        counter::CounterKey,
        counter_format::format_counter,
        element_kind::ElementKind,
        elements::cite::CiteElem,
        elements::r#ref::RefElem,
        introspector::Introspector,
        label::Label,
        layout_types::{LinkTarget, Point},
        locator::Locator,
        selector::Selector,
        source_result::SourceDiagnostic,
    },
};

use super::{FontMetrics, ImageSizer, Layouter};

/// Layout transparente do body com registo de página e posição (P460/P464).
pub(super) fn layout_label<M: FontMetrics, S: ImageSizer>(
    layouter: &mut Layouter<M, S>,
    body: &Content,
    label: Label,
) {
    let pos = layouter.flow_tag_point();
    layouter.layout_planned_child(
        crate::compiler::introspect::page_running::PlanEdge::LabelBody,
        body,
    );
    let page = layouter.current_page_number();
    layouter.record_label_position(label, page, pos);
}

/// Braço `Ref` (P462/P463) — resolve o número do elemento associado ao label
/// e envolve o texto num `FrameItem::Link` clicável para o destino interno.
///
/// Ordem de resolução:
/// 1. `Content::Label` numérico (heading/figure/equation/table) via
///    `Introspector::counter_key_for_label` + `counter_values_at`.
/// 2. Figure `Content::Labelled` via `figure_number_for_label` (fallback legacy).
/// 3. Texto resolvido `Content::Labelled` via `resolved_label_for` (fallback legacy).
/// 4. Label não encontrada → renderiza "?".
pub(super) fn layout_ref<M: FontMetrics, S: ImageSizer>(
    layouter: &mut Layouter<M, S>,
    elem: &RefElem,
) {
    // **P533** — `@key` é uma referência bibliográfica se a key existir no
    // BibStore. Neste caso, delegamos ao layout de `Cite` em vez de tratar
    // como referência cruzada genérica.
    if layouter.introspector.bib_entry_for_key(elem.name.as_str()).is_some() {
        let cite = CiteElem {
            key: elem.name.to_string(),
            supplement: elem.supplement.clone(),
            form: None,
            style: None,
        };
        let citation_location = layouter
            .page_running_pass
            .as_ref()
            .and_then(|pass| pass.cursor.as_ref())
            .and_then(|cursor| cursor.plan.node(cursor.packet))
            .and_then(|node| node.auxiliary_locations.first().copied())
            .or_else(|| {
                if layouter.page_running_pass.is_some() {
                    return None;
                }
                let next = Locator::from_seed(layouter.locator.checkpoint()).next();
                layouter
                    .introspector
                    .element_at(next)
                    .is_some_and(|element| {
                        matches!(element.source_body(), Content::Cite(e) if e.key == cite.key)
                    })
                    .then_some(next)
            });
        let previous_location = layouter.current_location;
        if let Some(location) = citation_location {
            layouter.locator.observe(location);
            layouter.current_location = Some(location);
            let page = std::num::NonZeroUsize::new(layouter.pages.len() + 1).unwrap();
            let point = Point {
                x: layouter.regions.current.cursor_x,
                y: layouter.regions.current.cursor_y,
            };
            layouter.record_location_position(
                location,
                crate::entities::position::Position { page, point },
                false,
            );
        }
        super::cite::layout(layouter, &cite);
        layouter.current_location = previous_location;
        return;
    }

    let target_label = Label(elem.name.to_string());
    if elem.form == crate::entities::elements::r#ref::RefForm::Normal {
        let targets = layouter.introspector.query(&Selector::Label(target_label.clone()));
        if targets
            .first()
            .is_some_and(|first| targets.iter().any(|target| target != first))
        {
            layouter.layout_errors.push(SourceDiagnostic::error(
                layouter.current_source_span,
                crate::entities::source_result::Message::new(
                    crate::entities::source_result::MessageKey::LabelOccursMultiple,
                    vec![crate::entities::source_result::MessageArg::Name(
                        elem.name.to_string(),
                    )],
                ),
            ));
            return;
        }
    }

    if elem.form == crate::entities::elements::r#ref::RefForm::Page {
        let known = layouter.introspector.query_by_label(&target_label).is_some()
            || layouter.introspector.counter_key_for_label(&target_label).is_some()
            || layouter.prior_label_page(&target_label).is_some();
        if !known && !layouter.exact_runtime_page_store().is_empty() {
            layouter.layout_errors.push(SourceDiagnostic::error(
                layouter.current_source_span,
                crate::entities::source_result::Message::new(
                    crate::entities::source_result::MessageKey::LabelDoesNotExist,
                    vec![crate::entities::source_result::MessageArg::Name(
                        elem.name.to_string(),
                    )],
                ),
            ));
            return;
        }
        let Some(page_number) = layouter.prior_label_page(&target_label) else {
            layout_ref_link_text(layouter, &target_label, "?");
            return;
        };
        let page = std::num::NonZeroUsize::new(page_number).unwrap();
        let Some(pattern) = layouter.exact_runtime_page_store().numbering_for_page(page)
        else {
            layouter.layout_errors.push(
                SourceDiagnostic::error(layouter.current_source_span, crate::entities::source_result::Message::new(crate::entities::source_result::MessageKey::CannotReferenceWithoutPageNumbering, vec![]))
                .with_hint(crate::entities::source_result::Message::new(crate::entities::source_result::MessageKey::TryEnablePageNumbering, vec![])),
            );
            return;
        };
        let number = match pattern {
            crate::entities::numbering::Numbering::Pattern(pattern) => {
                format_counter(&[page_number], pattern.as_str())
                    .unwrap_or_else(|| page_number.to_string())
            }
            crate::entities::numbering::Numbering::Func(_) => layouter
                .exact_runtime_page_store()
                .reference_numbering_for_page(page)
                .map(Content::plain_text)
                .unwrap_or_else(|| "?".to_string()),
        };
        let supplement = elem.supplement.clone().or_else(|| {
            layouter.exact_runtime_page_store().supplement_for_page(page).cloned()
        });
        let text = match supplement {
            Some(content) if !content.is_empty() => {
                format!("{}\u{a0}{}", content.plain_text(), number)
            }
            _ => number,
        };
        layout_ref_link_text(layouter, &target_label, &text);
        return;
    }

    // **P856** — label existe mas não é referenciável (texto, raw, equation
    // sem numbering, etc.). Verificação em primeiro lugar porque alguns
    // destes labels também são conhecidos por `query_by_label` (equations
    // emitem Tag) e ficariam escondidos pela verificação de `known`.
    match layouter.introspector.unreferencable_label_kind(&target_label) {
        Some(crate::entities::label_kind::UnreferencableKind::Raw) => {
            layouter.layout_errors.push(SourceDiagnostic::error(
                layouter.current_source_span,
                crate::entities::source_result::Message::new(
                    crate::entities::source_result::MessageKey::CannotReferenceRaw,
                    vec![],
                ),
            ));
            return;
        }
        Some(
            crate::entities::label_kind::UnreferencableKind::EquationWithoutNumbering,
        ) => {
            layouter.layout_errors.push(
                SourceDiagnostic::error(layouter.current_source_span, crate::entities::source_result::Message::new(crate::entities::source_result::MessageKey::CannotReferenceEquationWithoutNumbering, vec![]))
                .with_hint(crate::entities::source_result::Message::new(crate::entities::source_result::MessageKey::TryEnableEquationNumbering, vec![])),
            );
            return;
        }
        Some(crate::entities::label_kind::UnreferencableKind::Text)
        | Some(crate::entities::label_kind::UnreferencableKind::Other) => {
            layouter.layout_errors.push(SourceDiagnostic::error(
                layouter.current_source_span,
                crate::entities::source_result::Message::new(
                    crate::entities::source_result::MessageKey::CannotReferenceText,
                    vec![],
                ),
            ));
            return;
        }
        None => {}
    }

    // **P788** — validações do vanilla (antes: "?" / vazio em silêncio,
    // achados A8/A10 de P786). Mensagens medidas no vanilla 0.15.0.
    // Source transport supplies the nearest lexical origin; synthetic input
    // retains the initialized detached span.
    let known = layouter.introspector.counter_key_for_label(&target_label).is_some()
        || layouter.introspector.figure_number_for_label(&target_label).is_some()
        || layouter.introspector.resolved_label_for(&target_label).is_some()
        || layouter.introspector.query_by_label(&target_label).is_some();
    if !known {
        layouter.layout_errors.push(SourceDiagnostic::error(
            layouter.current_source_span,
            crate::entities::source_result::Message::new(
                crate::entities::source_result::MessageKey::LabelDoesNotExist,
                vec![crate::entities::source_result::MessageArg::Name(
                    elem.name.to_string(),
                )],
            ),
        ));
        return;
    }
    let heading_key = CounterKey::Selector(Selector::Kind(ElementKind::Heading));
    if layouter.introspector.counter_key_for_label(&target_label) == Some(&heading_key) {
        if let Some(loc) = layouter.introspector.query_by_label(&target_label) {
            if layouter.introspector.heading_has_numbering(loc) == Some(false) {
                layouter.layout_errors.push(
                    SourceDiagnostic::error(layouter.current_source_span, crate::entities::source_result::Message::new(crate::entities::source_result::MessageKey::CannotReferenceHeadingWithoutNumbering, vec![]))
                    .with_hint(crate::entities::source_result::Message::new(crate::entities::source_result::MessageKey::TryEnableHeadingNumbering, vec![])),
                );
                return;
            }
        }
    }
    let equation_key = CounterKey::Selector(Selector::Kind(ElementKind::Equation));
    if layouter.introspector.counter_key_for_label(&target_label) == Some(&equation_key) {
        if let Some(loc) = layouter.introspector.query_by_label(&target_label) {
            if layouter.introspector.equation_has_numbering(loc) == Some(false) {
                layouter.layout_errors.push(
                    SourceDiagnostic::error(layouter.current_source_span, crate::entities::source_result::Message::new(crate::entities::source_result::MessageKey::CannotReferenceEquationWithoutNumbering, vec![]))
                    .with_hint(crate::entities::source_result::Message::new(crate::entities::source_result::MessageKey::TryEnableEquationNumbering, vec![])),
                );
                return;
            }
        }
    }

    if let Some(location) = layouter.introspector.query_by_label(&target_label) {
        if let Some(Content::Figure(figure)) = layouter.introspector.element_at(location)
        {
            if figure.resolved_kind.is_some()
                && layouter.introspector.counter_key_for_label(&target_label).is_none()
            {
                layouter.layout_errors.push(SourceDiagnostic::error(layouter.current_source_span, crate::entities::source_result::Message::new(crate::entities::source_result::MessageKey::CannotReferenceFigureWithoutNumbering, vec![])));
                return;
            }
        }
    }

    if let Some(location) = layouter.introspector.query_by_label(&target_label) {
        if let Some(Content::Figure(figure)) = layouter.introspector.element_at(location)
        {
            if figure.resolved_kind.is_some() {
                let Some(key) =
                    layouter.introspector.counter_key_for_label(&target_label)
                else {
                    return;
                };
                let Some(values) = layouter.introspector.counter_values_at(key, location)
                else {
                    layouter.layout_errors.push(SourceDiagnostic::error(layouter.current_source_span, crate::entities::source_result::Message::new(crate::entities::source_result::MessageKey::FigureCounterSnapshotUnverified, vec![])));
                    return;
                };
                let number = values.last().map(usize::to_string).unwrap_or_default();
                let supplement = elem
                    .supplement
                    .clone()
                    .or_else(|| figure.resolved_supplement.clone().flatten());
                match supplement {
                    Some(supplement) if !supplement.is_empty() => {
                        let prepared = layouter.page_running_pass.as_ref()
                            .and_then(|pass| pass.cursor.as_ref())
                            .and_then(|cursor| cursor.plan.node(cursor.packet))
                            .is_some_and(|node| node.role == crate::compiler::introspect::page_running::PlanRole::PreparedReference);
                        let route = if prepared {
                            layouter.planned_child_cursor(crate::compiler::introspect::page_running::PlanEdge::PreparedReferenceSupplement)
                        } else {
                            None
                        };
                        layouter.layout_link_capture_mixed(
                            &[supplement, Content::text("\u{a0}"), Content::text(number)],
                            LinkTarget::Destination(target_label),
                            false,
                            &[route, None, None],
                        );
                    }
                    Some(_) | None => layouter.layout_link_capture(
                        &Content::text(number),
                        LinkTarget::Destination(target_label),
                        false,
                    ),
                }
                return;
            }
        }
    }

    if let Some(location) = layouter.introspector.query_by_label(&target_label) {
        if let Some(Content::Footnote(note)) = layouter.introspector.element_at(location)
        {
            if let Some(number) = layouter
                .introspector
                .counter_key_for_label(&target_label)
                .and_then(|key| layouter.introspector.flat_counter_at(key, location))
            {
                let marker = layouter
                    .introspector
                    .resolved_label_for(&target_label)
                    .map(str::to_owned)
                    .unwrap_or_else(|| {
                        format_counter(
                            &[number],
                            note.numbering
                                .as_ref()
                                .and_then(|numbering| numbering.as_pattern())
                                .unwrap_or("1"),
                        )
                        .unwrap_or_else(|| number.to_string())
                    });
                super::space::retract_weak(layouter);
                layouter.layout_link_capture(
                    &Content::superscript(Content::text(marker)),
                    LinkTarget::Destination(target_label),
                    false,
                );
                return;
            }
        }
    }

    let text = resolve_ref_text(layouter, elem, &target_label);

    layout_ref_link_text(layouter, &target_label, &text);
}

fn layout_ref_link_text<M: FontMetrics, S: ImageSizer>(
    layouter: &mut Layouter<M, S>,
    target_label: &Label,
    text: &str,
) {
    layouter.layout_link_capture(
        &Content::text(text),
        LinkTarget::Destination(target_label.clone()),
        false,
    );
}

/// Resolve o texto a renderizar para um `RefElem`.
fn resolve_ref_text<M: FontMetrics, S: ImageSizer>(
    layouter: &Layouter<M, S>,
    elem: &RefElem,
    target_label: &Label,
) -> String {
    // 1. Caminho P462: label associada a um elemento numerado via Content::Label.
    if let Some(key) = layouter.introspector.counter_key_for_label(target_label) {
        if let Some(loc) = layouter.introspector.query_by_label(target_label) {
            let heading_key = CounterKey::Selector(Selector::Kind(ElementKind::Heading));
            let equation_key =
                CounterKey::Selector(Selector::Kind(ElementKind::Equation));
            let formatted = if *key == heading_key {
                layouter
                    .introspector
                    .formatted_counter_at(key, loc)
                    .unwrap_or_default()
            } else if *key == equation_key {
                if let Some(number) =
                    layouter.introspector.equation_numbering_content(loc)
                {
                    let raw = number.plain_text();
                    raw.trim_matches(|c| c == '(' || c == ')').to_string()
                } else if let Some(pat) =
                    layouter.introspector.equation_numbering_pattern(loc)
                {
                    let raw = layouter
                        .introspector
                        .counter_values_at(key, loc)
                        .and_then(|vals| format_counter(vals, pat))
                        .unwrap_or_default();
                    raw.trim_matches(|c| c == '(' || c == ')').to_string()
                } else {
                    layouter
                        .introspector
                        .flat_counter_at(key, loc)
                        .map(|n| n.to_string())
                        .unwrap_or_default()
                }
            } else {
                // figure:*, table — número simples (P1073: paridade vanilla Equation 1, não (1)).
                layouter
                    .introspector
                    .flat_counter_at(key, loc)
                    .map(|n| n.to_string())
                    .unwrap_or_default()
            };

            let supplement = if *key == equation_key {
                elem.supplement
                    .clone()
                    .or_else(|| layouter.introspector.equation_supplement_content(loc))
                    .or_else(|| {
                        default_supplement_for_key(key, layouter.style.lang.as_ref())
                    })
            } else if *key == heading_key {
                elem.supplement
                    .clone()
                    .or_else(|| {
                        let resolved =
                            layouter.introspector.resolved_label_for(target_label)?;
                        let suffix = format!(" {formatted}");
                        let causal = resolved.strip_suffix(&suffix)?;
                        Some(Content::text(causal))
                    })
                    .or_else(|| {
                        default_supplement_for_key(key, layouter.style.lang.as_ref())
                    })
            } else if let Some(Content::Figure(figure)) =
                layouter.introspector.element_at(loc)
            {
                if figure.resolved_kind.is_some() {
                    elem.supplement
                        .clone()
                        .or_else(|| figure.resolved_supplement.clone().flatten())
                } else {
                    elem.supplement.clone().or_else(|| {
                        default_supplement_for_key(key, layouter.style.lang.as_ref())
                    })
                }
            } else {
                elem.supplement.clone().or_else(|| {
                    default_supplement_for_key(key, layouter.style.lang.as_ref())
                })
            };
            return match supplement {
                // P788 — join do vanilla (`realize_reference`): NBSP (U+A0)
                // entre suplemento não-vazio e número.
                Some(sup) => {
                    let sup = sup.plain_text();
                    if sup.is_empty() {
                        formatted
                    } else {
                        format!("{sup}\u{a0}{formatted}")
                    }
                }
                None => formatted,
            };
        }
    }

    // 2. Fallback legacy: figure Labelled (P1073: Figure/Figura com NBSP).
    if let Some(fig_num) = layouter.introspector.figure_number_for_label(target_label) {
        let prefix = elem
            .supplement
            .clone()
            .map(|s| format!("{}\u{a0}", s.plain_text()))
            .unwrap_or_else(|| {
                format!(
                    "{}\u{a0}",
                    figure_supplement_for_lang("image", layouter.style.lang.as_ref())
                )
            });
        return format!("{}{}", prefix, fig_num);
    }

    // 3. Fallback legacy: texto resolvido (ex: "Secção 1" para Labelled heading).
    if let Some(text) = layouter.introspector.resolved_label_for(target_label) {
        return text.to_string();
    }

    // 4. Label não encontrada (inalcançável desde P788 — a validação em
    // `layout_ref` erra antes; mantido por segurança).
    "?".to_string()
}

/// Supplement default por chave de counter (P462).
/// **P1459** — heading delega ao owner canónico. No caminho produtivo, a
/// língua causal vem de `resolved_labels`; este fallback cobre apenas
/// introspectors sintéticos/legacy sem esse transporte.
fn default_supplement_for_key(
    key: &CounterKey,
    lang: Option<&crate::entities::lang::Lang>,
) -> Option<Content> {
    match key {
        CounterKey::Selector(selector) => match selector {
            Selector::Kind(kind) => match kind {
                ElementKind::Heading => {
                    Some(Content::text(heading_supplement_for_lang(lang)))
                }
                ElementKind::Equation => {
                    let is_pt = lang.map(|l| l.as_str() == "pt").unwrap_or(false);
                    Some(Content::text(if is_pt { "Equação" } else { "Equation" }))
                }
                ElementKind::Table => {
                    let is_pt = lang.map(|l| l.as_str() == "pt").unwrap_or(false);
                    Some(Content::text(if is_pt { "Tabela" } else { "Table" }))
                }
                // These kinds have no implicit reference supplement.
                ElementKind::Figure
                | ElementKind::Citation
                | ElementKind::Metadata
                | ElementKind::State
                | ElementKind::StateUpdate
                | ElementKind::Outline
                | ElementKind::OutlineEntry
                | ElementKind::Bibliography
                | ElementKind::CounterUpdate
                | ElementKind::List
                | ElementKind::Enum
                | ElementKind::Par
                | ElementKind::Link
                | ElementKind::Raw
                | ElementKind::Quote
                | ElementKind::Footnote
                | ElementKind::StateDisplay
                | ElementKind::CounterDisplay
                | ElementKind::ContextBlock => None,
            },
            // Filtered/composite/native selectors do not imply a kind label.
            Selector::NativeElement(..)
            | Selector::Element { .. }
            | Selector::Label(..)
            | Selector::Location(..)
            | Selector::And(..)
            | Selector::Or(..)
            | Selector::Regex(..)
            | Selector::Where { .. }
            | Selector::Within { .. }
            | Selector::Before { .. }
            | Selector::After { .. } => None,
        },
        CounterKey::Str(s) if s.starts_with("figure:") => {
            let kind = s.strip_prefix("figure:").unwrap_or("image");
            Some(Content::text(figure_supplement_for_lang(kind, lang)))
        }
        // The string guard's false branch and page counters stay unlabeled.
        CounterKey::Str(_) | CounterKey::Page => None,
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn figure_reference_layout_source_transport_and_synthetic_default() {
        use crate::entities::{
            content::SourceContent, file_id::FileId, introspector::TagIntrospector,
            span::Span,
        };
        use comemo::Track;
        use std::{num::NonZeroU16, sync::Arc};
        let intr = TagIntrospector::empty();
        let span = Span::from_range(FileId::from_raw(NonZeroU16::new(1).unwrap()), 4..12);
        for source_span in [None, Some(span)] {
            let mut layouter = Layouter::new(
                super::super::FixedMetrics,
                super::super::NullImageSizer,
                11.0,
                (&intr as &dyn Introspector).track(),
            );
            let reference = Content::reference("missing");
            let content = source_span.map_or(reference.clone(), |span| {
                Content::Source(Arc::new(SourceContent { body: reference, span }))
            });
            layouter.layout_content(&content);
            assert_eq!(layouter.layout_errors.len(), 1);
            assert_eq!(
                layouter.layout_errors[0].span,
                source_span.unwrap_or_else(Span::detached)
            );
            assert_eq!(
                layouter.layout_errors[0].described(),
                "LabelDoesNotExist(missing)"
            );
        }
    }

    use super::*;
    use crate::entities::lang::Lang;
    use std::str::FromStr;

    #[test]
    fn p1458_figure_reference_uses_owner_localization_for_all_kinds() {
        let cases = [
            ("image", "de", "Abbildung"),
            ("table", "de", "Tabelle"),
            ("raw", "it", "Listato"),
        ];

        for (kind, language, expected) in cases {
            let key = CounterKey::Str(format!("figure:{kind}").into());
            let lang = Lang::from_str(language).unwrap();
            let actual = default_supplement_for_key(&key, Some(&lang))
                .expect("figure counter has a default supplement")
                .plain_text();
            assert_eq!(actual, expected, "kind={kind}, lang={language}");
        }
    }

    #[test]
    fn p1459_heading_reference_uses_canonical_owner_localization() {
        let key = CounterKey::Selector(Selector::Kind(ElementKind::Heading));
        let cases = [
            ("de", "Abschnitt"),
            ("es", "Sección"),
            ("fr", "Section"),
            ("it", "Sezione"),
            ("pt", "Seção"),
            ("en", "Section"),
        ];

        for (language, expected) in cases {
            let lang = Lang::from_str(language).unwrap();
            let actual = default_supplement_for_key(&key, Some(&lang))
                .expect("heading counter has a default supplement")
                .plain_text();
            assert_eq!(actual, expected, "lang={language}");
        }
    }
}

#[cfg(test)]
mod v16_d_tests {
    use super::*;
    use crate::entities::{
        func::Func, label::Label, locator::Locator, regex::Regex, value::Value,
    };

    #[test]
    fn v16_d_supplements_cover_every_kind_and_string_guard_residual() {
        let cases = [
            (ElementKind::Heading, Some("Section")),
            (ElementKind::Equation, Some("Equation")),
            (ElementKind::Table, Some("Table")),
            (ElementKind::Figure, None),
            (ElementKind::Citation, None),
            (ElementKind::Metadata, None),
            (ElementKind::State, None),
            (ElementKind::StateUpdate, None),
            (ElementKind::Outline, None),
            (ElementKind::OutlineEntry, None),
            (ElementKind::Bibliography, None),
            (ElementKind::CounterUpdate, None),
            (ElementKind::List, None),
            (ElementKind::Enum, None),
            (ElementKind::Par, None),
            (ElementKind::Link, None),
            (ElementKind::Raw, None),
            (ElementKind::Quote, None),
            (ElementKind::Footnote, None),
            (ElementKind::StateDisplay, None),
            (ElementKind::CounterDisplay, None),
            (ElementKind::ContextBlock, None),
        ];
        for (kind, expected) in cases {
            let actual = default_supplement_for_key(
                &CounterKey::Selector(Selector::Kind(kind)),
                None,
            );
            assert_eq!(
                actual.map(|c| c.plain_text()),
                expected.map(str::to_string),
                "{kind:?}"
            );
        }
        for (language, equation, table) in
            [("pt", "Equação", "Tabela"), ("de", "Equation", "Table")]
        {
            let lang: crate::entities::lang::Lang = language.parse().unwrap();
            for (kind, expected) in
                [(ElementKind::Equation, equation), (ElementKind::Table, table)]
            {
                assert_eq!(
                    default_supplement_for_key(
                        &CounterKey::Selector(Selector::Kind(kind)),
                        Some(&lang)
                    )
                    .unwrap()
                    .plain_text(),
                    expected
                );
            }
        }
        for key in [
            CounterKey::Page,
            CounterKey::Str("".into()),
            CounterKey::Str("figure".into()),
            CounterKey::Str("user".into()),
            CounterKey::Str("xfigure:image".into()),
        ] {
            assert!(default_supplement_for_key(&key, None).is_none(), "{key:?}");
        }
        // Empty/unknown suffixes are still figure-prefixed keys, not the
        // guard-false class, and retain the language owner's fallback.
        for suffix in ["", "image", "table", "raw", "unknown"] {
            let key = CounterKey::Str(format!("figure:{suffix}").into());
            assert_eq!(
                default_supplement_for_key(&key, None).unwrap().plain_text(),
                figure_supplement_for_lang(suffix, None)
            );
        }
    }

    #[test]
    fn v16_d_filtered_native_and_composite_selectors_do_not_invent_supplements() {
        let native = Func::native("v16_d_never_run", |_, _, _, _| {
            panic!("supplement executes no function")
        });
        let heading = Selector::Kind(ElementKind::Heading);
        let selectors = [
            Selector::NativeElement(native.clone()),
            Selector::Element { function: native, fields: Default::default() },
            Selector::Label(Label("heading".into())),
            Selector::Location(Locator::new().next()),
            Selector::And(vec![heading.clone()].into()),
            Selector::Or(vec![heading.clone()].into()),
            Selector::Regex(Regex::new("heading").unwrap()),
            Selector::Where {
                base: Box::new(heading.clone()),
                field: "level".into(),
                value: Box::new(Value::Int(1)),
            },
            Selector::Within {
                base: Box::new(heading.clone()),
                ancestor: Box::new(heading.clone()),
            },
            Selector::Before {
                base: Box::new(heading.clone()),
                end: Box::new(heading.clone()),
                inclusive: true,
            },
            Selector::After {
                base: Box::new(heading.clone()),
                start: Box::new(heading),
                inclusive: false,
            },
        ];
        for selector in selectors {
            assert!(
                default_supplement_for_key(&CounterKey::Selector(selector.clone()), None)
                    .is_none(),
                "{selector:?}"
            );
        }
    }
}

#[cfg(test)]
mod figure_morphology_tests {
    use super::*;
    use crate::entities::{
        elements::figure::{FigureElem, FigureKind},
        func::Func,
        introspector::{FigureCounterSnapshot, TagIntrospector},
        layout_types::{FrameItem, FrameVisitor},
        location::Location,
        value::IntrospectedContent,
    };
    use comemo::Track;
    use std::sync::Arc;

    #[test]
    fn figure_reference_keeps_resolved_supplement_strong_morphology() {
        let kind = FigureKind::Element(Func::native(
            "image",
            crate::compiler::stdlib::native_image,
        ));
        let key = crate::compiler::introspect::figure_counters::figure_counter_key(&kind);
        let location = Location::from_raw(71);
        let label = Label("rich".into());
        let mut intr = TagIntrospector::empty();
        intr.counters.observe_location(location);
        intr.labels.add(label.clone(), location);
        intr.label_to_counter_key.insert(label, key.clone());
        intr.figure_counter_snapshots
            .push(FigureCounterSnapshot { key, history: vec![(location, vec![3])] });
        let figure = FigureElem {
            placement: None,
            resolved_placement: None,
            body: Content::Empty,
            caption: None,
            kind: None,
            resolved_kind: Some(kind),
            supplement: None,
            resolved_supplement: Some(Some(Content::strong(Content::text("Figure")))),
        };
        intr.elements.insert(
            location,
            IntrospectedContent::new(Content::Figure(Arc::new(figure)), None),
        );
        let mut layouter = Layouter::new(
            super::super::FixedMetrics,
            super::super::NullImageSizer,
            11.0,
            (&intr as &dyn Introspector).track(),
        );
        layouter.layout_content(&Content::reference("rich"));
        assert!(layouter.layout_errors.is_empty());
        let document = layouter.finish();
        struct Bold(bool);
        impl FrameVisitor for Bold {
            fn visit_text(&mut self, item: &FrameItem) {
                if let FrameItem::Text { text, style, .. } = item {
                    if text.as_str().contains("Figure") && style.bold {
                        self.0 = true;
                    }
                }
            }
        }
        let mut bold = Bold(false);
        for page in &document.pages {
            bold.visit_items(&page.items);
        }
        assert!(bold.0, "Figure reference must retain the resolved Content morphology");
        assert!(document
            .plain_text()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .contains("Figure 3"));
    }
}

#[cfg(test)]
mod issue_8935_residual_tests {
    use super::*;
    use crate::entities::{
        elements::footnote::FootnoteElem,
        image_sizer::NullImageSizer,
        layout_types::{FrameItem, FrameVisitor},
    };
    use comemo::Track;
    use std::sync::Arc;

    #[test]
    fn issue_8935_residual_reference_keeps_original_numbering_and_superscript() {
        struct MarkerStyle(bool);
        impl FrameVisitor for MarkerStyle {
            fn visit_text(&mut self, item: &FrameItem) {
                if let FrameItem::Text { style, .. } = item {
                    self.0 = true;
                    assert!(
                        style.superscript,
                        "note reference must preserve marker morphology"
                    );
                }
            }
        }
        for (pattern, expected) in [("a", "b"), ("I", "II"), ("1", "2")] {
            let body = Content::sequence(vec![
                Content::footnote(Content::text("FIRST")),
                Content::label_auto(
                    "n".to_owned(),
                    Content::Footnote(Arc::new(FootnoteElem {
                        body: Content::text("SECOND"),
                        numbering: Some(pattern.into()),
                        reference: None,
                    })),
                ),
            ]);
            let intr = crate::compiler::introspect::introspect(&body);
            let mut l = Layouter::new(
                super::super::FixedMetrics,
                NullImageSizer,
                11.0,
                (&intr as &dyn Introspector).track(),
            );
            l.layout_content(&Content::reference("n"));
            assert!(l.layout_errors.is_empty(), "{:?}", l.layout_errors);
            assert!(
                l.pending_footnote_bodies.is_empty(),
                "a reference is not another declaration"
            );
            let doc = l.finish();
            assert_eq!(doc.plain_text(), expected);
            let mut style = MarkerStyle(false);
            for page in &doc.pages {
                style.visit_items(&page.items);
            }
            assert!(style.0, "actual reference paint required");
        }
    }
}

#[cfg(test)]
mod footnote_columns_tests {

    use crate::compiler::layout::{FixedMetrics, Layouter};
    use crate::entities::{
        content::Content,
        image_sizer::NullImageSizer,
        introspector::{Introspector, TagIntrospector},
        layout_types::{PageMarginSpec, PageMargins, Pt},
        style_chain::StyleChain,
        value::Value,
    };
    use comemo::Track;
    fn make(intr: &TagIntrospector) -> Layouter<'_, FixedMetrics, NullImageSizer> {
        let mut l = Layouter::new(
            FixedMetrics,
            NullImageSizer,
            10.0,
            (intr as &dyn Introspector).track(),
        );
        l.page_config.width = 200.0;
        l.page_config.height = 150.0;
        l.page_config.margin = PageMargins::uniform(10.0);
        l.page_config.margin_spec = PageMarginSpec::uniform(10.0);
        l.regions.current.width = 200.0;
        l.regions.current.height = 150.0;
        l.regions.current.cursor_x = Pt(10.0);
        l.regions.current.line_start_x = Pt(10.0);
        l.regions.current.cursor_y = Pt(10.0);
        l.initial_baseline_pending = true;
        l
    }

    #[test]
    fn footnote_columns_reference_uses_original_scope_not_reference_scope() {
        let chain = StyleChain::default_chain()
            .push_custom("footnote.numbering", Value::Str("a".into()));
        let body = Content::styled(
            Content::label_auto("n".to_owned(), Content::footnote(Content::text("NOTE"))),
            crate::entities::style::Styles::from_delta(chain.collapse()),
        );
        let intr = crate::compiler::introspect::introspect(&body);
        let mut l = make(&intr);
        l.layout_content(&Content::reference("n"));
        assert_eq!(l.finish().plain_text(), "a");
    }
}

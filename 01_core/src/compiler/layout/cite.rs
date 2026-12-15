//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/layout/cite.md
//! @prompt-hash ba633ee8
//! @layer L1
//! @updated 2026-06-23
//!
//! Atomização (ADR-0109, P381): o layout de `Cite` movido do monólito
//! `layout_content` para o arquivo da feature (forma B). Content-preserving.
//!
//! **P418** — renderização CSL via cache pré-computado. Fallback local por
//! `form` quando o cache não contém a key.

use crate::entities::citation_form::CitationForm;
use crate::entities::citation_style::CitationStyle;
use crate::entities::content::Content;
use crate::entities::element_kind::ElementKind;
use crate::entities::elements::cite::CiteElem;
use crate::entities::introspector::Introspector;
use crate::entities::source_result::{Message, MessageArg, MessageKey, SourceDiagnostic};

use super::{FontMetrics, ImageSizer, Layouter};

fn uncovered_citation<M: FontMetrics, S: ImageSizer>(
    layouter: &Layouter<M, S>,
    key: &str,
) -> Option<MessageKey> {
    let bibliographies =
        layouter.introspector.query_by_kind(ElementKind::Bibliography).len();
    if bibliographies == 0 {
        Some(MessageKey::CiteWithoutBibliography)
    } else if layouter.introspector.bib_entry_for_key(key).is_some() {
        None
    } else if bibliographies == 1 {
        Some(MessageKey::CiteKeyNotInBibliography)
    } else {
        Some(MessageKey::CiteKeyNotInAnyBibliography)
    }
}

fn args_for(message: MessageKey, key: &str) -> Vec<MessageArg> {
    if message == MessageKey::CiteWithoutBibliography {
        Vec::new()
    } else {
        vec![MessageArg::Name(key.to_owned())]
    }
}

/// Layout de `cite(...)`: usa cache CSL se disponível; senão fallback por form.
///
/// **P472** — ibid: quando a mesma key é citada consecutivamente (estilo
/// numérico), a segunda citação emite "ibid." em vez de "[N]".
pub(super) fn layout<M: FontMetrics, S: ImageSizer>(
    layouter: &mut Layouter<M, S>,
    e: &CiteElem,
) {
    if let Some(key) = uncovered_citation(layouter, &e.key) {
        layouter.report_once(SourceDiagnostic::error(
            layouter.current_source_span,
            Message::new(key, args_for(key, &e.key)),
        ));
    }
    let form = e.form.unwrap_or_default();
    // P468: default numérico para bibliografia; None ↔ Numeric fallback.
    let style = e.style.unwrap_or_default();

    if let Some(content) = layouter
        .bib_render_cache
        .as_ref()
        .and_then(|c| c.citations.get(&form))
        .and_then(|m| m.get(&e.key))
        .cloned()
    {
        layouter.last_cited_key = Some(e.key.clone());
        let Some(supplement) = &e.supplement else {
            layouter.layout_unindexed(&content);
            return;
        };
        let locators = layouter.citation_locators.clone();
        let around = locators.as_ref().and_then(|l| l.around(form, &e.key));
        layouter.layout_unindexed(around.map_or(&content, |(before, _)| before));
        layouter.layout_planned_child(
            crate::compiler::introspect::page_running::PlanEdge::CitationSupplement,
            supplement,
        );
        if let Some((_, after)) = around {
            layouter.layout_unindexed(after);
        }
        return;
    }

    // Fallback local P418/P468.
    let key = &e.key;
    let entry = layouter.introspector.bib_entry_for_key(key);

    // P472: ibid — mesma key consecutivamente (estilo numérico, forma normal).
    let is_ibid = style == CitationStyle::Numeric
        && form == CitationForm::Normal
        && layouter.last_cited_key.as_deref() == Some(key.as_str());

    // P473: op. cit. — key já citada antes mas não consecutivamente.
    let is_op_cit = style == CitationStyle::Numeric
        && form == CitationForm::Normal
        && !is_ibid
        && layouter.previously_cited_keys.contains(key.as_str());

    // Actualiza previously_cited_keys com a key anterior ANTES de actualizar last_cited_key.
    if let Some(prev) = layouter.last_cited_key.take() {
        layouter.previously_cited_keys.insert(prev);
    }
    layouter.last_cited_key = Some(key.clone());

    if is_ibid {
        layouter.layout_content(&Content::text("ibid.".to_string()));
        if let Some(s) = &e.supplement {
            layouter.layout_planned_child(
                crate::compiler::introspect::page_running::PlanEdge::CitationSupplement,
                s,
            );
        }
        return;
    }

    if is_op_cit {
        let n_str = crate::entities::introspector::Introspector::citation_number_for_key(
            &*layouter.introspector,
            key,
        )
        .or_else(|| {
            crate::entities::introspector::Introspector::bib_number_for_key(
                &*layouter.introspector,
                key,
            )
        })
        .map(|n| n.to_string())
        .unwrap_or_else(|| key.clone());
        let author_abbrev = entry
            .map(|e| e.author.split(',').next().unwrap_or(&e.key).to_string())
            .unwrap_or_else(|| key.clone());
        let text = format!("[{}] {}, op. cit.", n_str, author_abbrev);
        layouter.layout_content(&Content::text(text));
        if let Some(s) = &e.supplement {
            layouter.layout_planned_child(
                crate::compiler::introspect::page_running::PlanEdge::CitationSupplement,
                s,
            );
        }
        return;
    }

    // P468: número de citação — citation_number (order of first appearance) se
    // disponível; caso contrário bib_number (legado assign_number); fallback [key].
    let numeric_n = |intr: &_| -> String {
        crate::entities::introspector::Introspector::citation_number_for_key(intr, key)
            .or_else(|| {
                crate::entities::introspector::Introspector::bib_number_for_key(intr, key)
            })
            .map(|n| format!("[{}]", n))
            .unwrap_or_else(|| format!("[{}]", key))
    };
    let text = match (style, form, entry) {
        // Normal+Numeric: só usa número se a entry bibliográfica existe.
        (CitationStyle::Numeric, CitationForm::Normal, Some(_)) => {
            numeric_n(&*layouter.introspector)
        }
        (CitationStyle::Numeric, CitationForm::Normal, None) => format!("[{}]", key),
        (CitationStyle::Numeric, CitationForm::Prose, Some(e)) => {
            let n = crate::entities::introspector::Introspector::citation_number_for_key(
                &*layouter.introspector,
                key,
            )
            .or_else(|| {
                crate::entities::introspector::Introspector::bib_number_for_key(
                    &*layouter.introspector,
                    key,
                )
            })
            .map(|n| n.to_string())
            .unwrap_or_else(|| key.clone());
            format!("{} [{}]", e.author, n)
        }
        (CitationStyle::Numeric, CitationForm::Author, Some(e)) => e.author.clone(),
        (CitationStyle::Numeric, CitationForm::Year, Some(e)) => e.year.to_string(),
        (_, CitationForm::Normal, _) => format!("[{}]", key),
        (_, CitationForm::Prose, Some(e)) => format!("{} ({})", e.author, e.year),
        (_, CitationForm::Author, Some(e)) => e.author.clone(),
        (_, CitationForm::Year, Some(e)) => e.year.to_string(),
        (_, _, None) => format!("[{}]", key),
    };
    layouter.layout_content(&Content::text(text));
    if let Some(s) = &e.supplement {
        layouter.layout_planned_child(
            crate::compiler::introspect::page_running::PlanEdge::CitationSupplement,
            s,
        );
    }
}

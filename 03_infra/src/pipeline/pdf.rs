//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/infra/pipeline/pdf.md
//! @prompt-hash 29c067d7
//! @layer L3
//! @updated 2026-11-07
//!
//! Possui todas as fachadas PDF, os resolvedores documentais e o dispatch font-aware. Conserva os wrappers de compatibilidade, DocumentID, StreamMode, tagged, pretty, pages, standard, diagnósticos UA-1, attachments e oráculo. Recebe o documento paginado pelo owner próprio.

use super::*;
use typst_core::entities::source_result::{Message, MessageArg, MessageKey};

/// Pipeline completo `Source` → bytes PDF.
///
/// Retorna `(Ok(pdf_bytes), warnings)` em sucesso ou
/// `(Err(errors), warnings)` em falha. Warnings são sempre
/// devolvidos, mesmo em erro — caller decide se os imprime.
///
/// Dispatch font-aware (Passo 140B, ADR-0055): se o documento
/// contém `#set text(font: ...)` e a primeira família resolve em
/// `world.book()`, embute a font via `export_pdf_with_font`.
/// Caso contrário, fallback `export_pdf` (Helvetica Type1). MVP
/// single-font per document — spans com font diferente após a
/// primeira são silenciosamente ignorados.
pub fn compile_to_pdf_bytes(
    world: &dyn World,
    source: &Source,
    stream_mode: StreamMode,
    pdf_tags: PdfTags,
) -> (Result<Vec<u8>, Vec<SourceDiagnostic>>, Vec<SourceDiagnostic>) {
    compile_to_pdf_bytes_full_error(world, source, false, stream_mode, pdf_tags)
}

/// Internal variant com instrumentação de tempos e `full_error`.
#[doc(hidden)]
pub fn compile_to_pdf_bytes_with_timings_full_error(
    world: &dyn World,
    source: &Source,
    full_error: bool,
    stream_mode: StreamMode,
    pdf_tags: PdfTags,
) -> (Result<Vec<u8>, Vec<SourceDiagnostic>>, Vec<SourceDiagnostic>, Timings) {
    compile_to_pdf_bytes_with_timings_full_error_and_document_id(
        world,
        source,
        full_error,
        None,
        stream_mode,
        pdf_tags,
    )
}

/// **P617** — variant com `DocumentID` externo e instrumentação de tempos.
#[doc(hidden)]
pub fn compile_to_pdf_bytes_with_timings_full_error_and_document_id(
    world: &dyn World,
    source: &Source,
    full_error: bool,
    document_id: Option<[u8; 16]>,
    stream_mode: StreamMode,
    pdf_tags: PdfTags,
) -> (Result<Vec<u8>, Vec<SourceDiagnostic>>, Vec<SourceDiagnostic>, Timings) {
    compile_to_pdf_bytes_with_timings_full_error_and_document_id_with_features(
        world,
        source,
        full_error,
        document_id,
        stream_mode,
        pdf_tags,
        typst_core::entities::compiler_features::Features::default(),
    )
}

#[doc(hidden)]
pub fn compile_to_pdf_bytes_with_timings_full_error_and_document_id_with_features(
    world: &dyn World,
    source: &Source,
    full_error: bool,
    document_id: Option<[u8; 16]>,
    stream_mode: StreamMode,
    pdf_tags: PdfTags,
    features: typst_core::entities::compiler_features::Features,
) -> (Result<Vec<u8>, Vec<SourceDiagnostic>>, Vec<SourceDiagnostic>, Timings) {
    compile_to_pdf_bytes_with_timings_full_error_and_document_id_with_features_and_serialization(
        world,
        source,
        full_error,
        document_id,
        stream_mode,
        pdf_tags,
        features,
        PdfSerializationMode::Compact,
    )
}

#[doc(hidden)]
#[expect(
    clippy::too_many_arguments,
    reason = "C101: Wrapper público converte PdfTags/serialization explícitos em overrides Some, preservando features, ID, modo e retorno de tempos"
)]
pub fn compile_to_pdf_bytes_with_timings_full_error_and_document_id_with_features_and_serialization(
    world: &dyn World,
    source: &Source,
    full_error: bool,
    document_id: Option<[u8; 16]>,
    stream_mode: StreamMode,
    pdf_tags: PdfTags,
    features: typst_core::entities::compiler_features::Features,
    serialization: PdfSerializationMode,
) -> (Result<Vec<u8>, Vec<SourceDiagnostic>>, Vec<SourceDiagnostic>, Timings) {
    compile_to_pdf_bytes_with_timings_full_error_and_document_id_with_features_and_tagged_and_pretty_override(
        world,
        source,
        full_error,
        document_id,
        stream_mode,
        Some(matches!(pdf_tags, PdfTags::Enabled)),
        features,
        Some(matches!(serialization, PdfSerializationMode::Pretty)),
    )
}

/// **P1467** — resolve a precedência `--pdf-tagged` (override explícito) >
/// `#set format.pdf(tagged: ...)` (documento) > `auto` (habilitado, sem
/// seleção de páginas — P1468 revisita). Mesmo padrão de `resolve_svg_pretty`/
/// `resolve_html_pretty`.
fn resolve_pdf_tags(
    tagged_override: Option<bool>,
    options: &DocumentFormatOptions,
) -> PdfTags {
    let enabled = match tagged_override {
        Some(explicit) => explicit,
        None => match options.pdf.tagged {
            PdfTagged::Explicit(value) => value,
            // Sem seleção de páginas (P1468 revisita): auto resolve habilitado.
            PdfTagged::Auto => true,
        },
    };
    if enabled {
        PdfTags::Enabled
    } else {
        PdfTags::Disabled
    }
}

/// **P1468** — estende `resolve_pdf_tags` com a precedência `pages_override`
/// (CLI, `--pages`) > `options.pdf.pages` (documento, `#set format.pdf
/// (pages: ...)`) > `None` (todas as páginas), e decide a interação com
/// `tagged` medida em `typst-pdf/src/lib.rs:95-118` do vanilla ratificado:
/// documento pedindo `tagged: true` explícito + `pages` ativo é erro
/// (`"cannot enable tagged PDF and export a page range"`); `tagged` que só
/// resolveria `Enabled` por `Auto` produz o warning documental (2 hints) e
/// força `Disabled`; `tagged` já `Disabled` (CLI ou documento explícitos)
/// não emite diagnóstico novo. A checagem CLI-only (`--pdf-tagged=true` +
/// `--pages`) é barrada antes desta função, em `wiring.md` — aqui só é
/// alcançável o `tagged_override == Some(true)` caso o gate de wiring não
/// tenha corrido (mantém `Enabled` sem diagnóstico, mesmo comportamento
/// anterior). Sem `pages` resolvido, delega integralmente a
/// `resolve_pdf_tags` (comportamento P1467 byte-idêntico).
pub(super) fn resolve_pdf_pages_and_tags(
    pages_override: Option<PageRanges>,
    tagged_override: Option<bool>,
    options: &DocumentFormatOptions,
) -> SourceResult<(Option<PageRanges>, PdfTags, Vec<SourceDiagnostic>)> {
    let pages = pages_override.or_else(|| options.pdf.pages.clone());
    let Some(pages) = pages else {
        return Ok((None, resolve_pdf_tags(tagged_override, options), Vec::new()));
    };

    let (tags, diagnostics) = match (tagged_override, &options.pdf.tagged) {
        (Some(false), _) => (PdfTags::Disabled, Vec::new()),
        // Combinação CLI-only barrada em `wiring.md` antes de chegar aqui;
        // preservada como não-erro se alcançada por outra via (ex.: teste
        // directo desta função).
        (Some(true), _) => (PdfTags::Enabled, Vec::new()),
        (None, PdfTagged::Explicit(false)) => (PdfTags::Disabled, Vec::new()),
        (None, PdfTagged::Explicit(true)) => {
            return Err(vec![SourceDiagnostic::error(
                Span::detached(),
                Message::plain(MessageKey::CannotEnableTaggedPdfWithPageRange),
            )]);
        }
        (None, PdfTagged::Auto) => (
            PdfTags::Disabled,
            vec![SourceDiagnostic::warning(
                Span::detached(),
                Message::plain(MessageKey::PageRangeDisablesPdfTagging),
            )
            .with_hint(Message::plain(MessageKey::ResultingPdfInaccessible))
            .with_hint(Message::plain(MessageKey::SetPdfTaggedFalseToSilence))],
        ),
    };

    Ok((Some(pages), tags, diagnostics))
}

/// **P1469** (escopo reduzido — contrato de linguagem) — nome de exibição
/// do perfil acessível ativo em `standards` (`a-1a`/`a-2a`/`a-3a`/`ua-1`),
/// ou `None` se nenhum dos quatro perfis acessíveis está presente.
/// Espelha `typst-pdf/src/lib.rs:120-143` do vanilla ratificado (a lista
/// dos quatro perfis "acessíveis" — não confundir com `a-1b`/`a-2b`/etc.,
/// que não exigem tagging).
fn pdf_standards_accessible_name(standards: &PdfStandards) -> Option<&'static str> {
    if let Some(archival @ (PdfArchival::A1a | PdfArchival::A2a | PdfArchival::A3a)) =
        standards.archival
    {
        return Some(archival.label());
    }
    if let Some(accessibility @ PdfAccessibility::Ua1) = standards.accessibility {
        return Some(accessibility.label());
    }
    None
}

/// **P1469** (escopo reduzido — contrato de linguagem) — estende
/// `resolve_pdf_pages_and_tags` (P1468) com a resolução de
/// `format.pdf.standard` (precedência CLI > documento > `PdfStandards::
/// default()`, Núcleo `format-option-precedence`) e a checagem documental
/// completa `standard`+`tagged` (depois de CLI+documento combinados),
/// espelhando `typst-pdf/src/lib.rs:120-143` do vanilla ratificado. A
/// checagem CLI-only equivalente (só a lista crua da CLI) pertence a
/// `wiring.md` P1469.
pub(super) fn resolve_pdf_pages_tags_and_standards(
    pages_override: Option<PageRanges>,
    tagged_override: Option<bool>,
    standard_override: Option<PdfStandards>,
    options: &DocumentFormatOptions,
) -> SourceResult<(Option<PageRanges>, PdfTags, PdfStandards, Vec<SourceDiagnostic>)> {
    let (pages, tags, diagnostics) =
        resolve_pdf_pages_and_tags(pages_override, tagged_override, options)?;

    let standards =
        standard_override.unwrap_or_else(|| options.pdf.standard.unwrap_or_default());

    if let Some(name) = pdf_standards_accessible_name(&standards) {
        if tags == PdfTags::Disabled {
            // A causa raiz de `Disabled` é distinguível pelo warning que
            // `resolve_pdf_pages_and_tags` já produziu no ramo `Auto` +
            // `pages` — reaproveitada aqui sem recalcular (contrato do L0).
            let caused_by_pages = diagnostics
                .iter()
                .any(|d| d.message.key == MessageKey::PageRangeDisablesPdfTagging);
            let mut diag = SourceDiagnostic::error(
                Span::detached(),
                Message::new(
                    MessageKey::CannotDisableTaggingForStandard,
                    vec![MessageArg::Name(name.to_string())],
                ),
            );
            if caused_by_pages {
                diag = diag.with_hint(Message::plain(MessageKey::PagesImplyTaggedFalse));
            }
            return Err(vec![diag]);
        }
    }

    Ok((pages, tags, standards, diagnostics))
}

/// **P1480** — PDF/UA-1 exige `document(title:)` (krilla `ValidationError::
/// NoDocumentTitle`, medido em typst-passo-1480.md §0: vanilla recusa
/// compilar sob `--pdf-standard ua-1` sem título; cristalino compilava
/// silenciosamente antes desta checagem). Mensagem/hint byte-idênticos ao
/// vanilla (`typst-pdf/src/convert.rs:748-752`); `prefix` fixo em
/// `"PDF/UA-1"` — combinação com archival não medida, ver `infra/
/// pipeline.md` §P1480. Função pura, testável isoladamente do mesmo modo
/// que `resolve_pdf_pages_tags_and_standards` (P1469).
fn require_ua1_document_title(
    doc: &PagedDocument,
    standards: &PdfStandards,
) -> Option<SourceDiagnostic> {
    if matches!(standards.accessibility, Some(PdfAccessibility::Ua1))
        && doc.document_info.title.is_none()
    {
        Some(
            SourceDiagnostic::error(
                Span::detached(),
                Message::plain(MessageKey::PdfUa1MissingDocumentTitle),
            )
            .with_hint(Message::plain(MessageKey::TrySetDocumentTitle)),
        )
    } else {
        None
    }
}

/// P1481: imagens reais precisam de texto alternativo sob PDF/UA-1.
pub(super) fn require_ua1_image_alt(
    doc: &PagedDocument,
    standards: &PdfStandards,
) -> Option<SourceDiagnostic> {
    if !matches!(standards.accessibility, Some(PdfAccessibility::Ua1)) {
        return None;
    }
    fn missing(items: &[FrameItem]) -> bool {
        items.iter().any(|item| match item {
            FrameItem::Image { alt, .. } => alt.is_none(),
            FrameItem::Semantic {
                kind: typst_core::entities::layout_types::SemanticKind::Artifact(_),
                ..
            } => false,
            FrameItem::TextReplacement { items, .. }
            | FrameItem::Semantic { items, .. }
            | FrameItem::Group { items, .. }
            | FrameItem::Link { items, .. } => missing(items),
            FrameItem::TextSeparator { .. }
            | FrameItem::Text { .. }
            | FrameItem::TextShaped { .. }
            | FrameItem::Line { .. }
            | FrameItem::Glyph { .. }
            | FrameItem::Shape { .. } => false,
        })
    }
    if doc.pages.iter().any(|page| missing(&page.items)) {
        Some(
            SourceDiagnostic::error(
                Span::detached(),
                Message::plain(MessageKey::PdfUa1MissingAltText),
            )
            .with_hint(Message::plain(MessageKey::AddAltTextHint)),
        )
    } else {
        None
    }
}

/// Gates do target PDF partilhados pelas rotas isolada e bundle.
/// A ordem é observável quando um documento falha mais de uma validação.
fn require_consistent_spot_fallbacks(
    doc: &PagedDocument,
    standards: &PdfStandards,
) -> Option<SourceDiagnostic> {
    use typst_core::entities::document_format_options::PdfArchival;
    match standards.archival? {
        PdfArchival::A1a | PdfArchival::A1b => return None,
        PdfArchival::A2a
        | PdfArchival::A2b
        | PdfArchival::A2u
        | PdfArchival::A3a
        | PdfArchival::A3b
        | PdfArchival::A3u
        | PdfArchival::A4
        | PdfArchival::A4f
        | PdfArchival::A4e => {}
    }
    let colorant = crate::export::inconsistent_spot_colorant(doc)?;
    let name = match colorant.name {
        Some(name) => typst_core::entities::value::Value::Str(name),
        None => typst_core::entities::value::Value::None,
    };
    let repr = typst_core::compiler::eval::repr_value_for_serialization(&name);
    Some(
        SourceDiagnostic::error(
            Span::detached(),
            Message::new(
                MessageKey::SpotColorantDistinctFallbacks,
                vec![MessageArg::Text(repr)],
            ),
        )
        .with_hint(Message::plain(MessageKey::DefineSpotColorantOnce)),
    )
}

pub(super) fn validate_pdf_document(
    doc: &PagedDocument,
    standards: &PdfStandards,
) -> Option<SourceDiagnostic> {
    if let Some(diag) = require_ua1_document_title(doc, standards) {
        return Some(diag);
    }
    if let Some(diag) = require_ua1_image_alt(doc, standards) {
        return Some(diag);
    }
    if let Some(diag) = require_consistent_spot_fallbacks(doc, standards) {
        return Some(diag);
    }
    let mut attachment_paths = HashSet::new();
    for attachment in &doc.attachments {
        if !attachment_paths.insert(attachment.path.clone()) {
            return Some(SourceDiagnostic::error(
                Span::detached(),
                Message::new(
                    MessageKey::AttachedFileTwice,
                    vec![MessageArg::Text(attachment.path.to_string())],
                ),
            ));
        }
    }
    None
}

/// **P1467** — resolve a precedência `--pretty` (override explícito) >
/// `#set format.pdf(pretty: ...)` (documento) > `false`.
pub(super) fn resolve_pdf_pretty(
    pretty_override: Option<bool>,
    options: &DocumentFormatOptions,
) -> PdfSerializationMode {
    if pretty_override.unwrap_or(options.pdf.pretty) {
        PdfSerializationMode::Pretty
    } else {
        PdfSerializationMode::Compact
    }
}

struct PdfCompileRequest<'a> {
    session: Option<&'a PdfCompileSession>,
    full_error: bool,
    document_id: Option<[u8; 16]>,
    stream_mode: StreamMode,
    pdf_tagged_override: Option<bool>,
    features: typst_core::entities::compiler_features::Features,
    pretty_override: Option<bool>,
    pages_override: Option<PageRanges>,
    standard_override: Option<PdfStandards>,
    oracle: bool,
}

fn compile_to_pdf_bytes_impl(
    world: &dyn World,
    source: &Source,
    request: PdfCompileRequest<'_>,
    timings: &mut Timings,
) -> (Result<Vec<u8>, Vec<SourceDiagnostic>>, Vec<SourceDiagnostic>) {
    let PdfCompileRequest {
        session,
        full_error,
        document_id,
        stream_mode,
        pdf_tagged_override,
        features,
        pretty_override,
        pages_override,
        standard_override,
        oracle,
    } = request;
    let (doc_result, mut warnings) = super::paged::compile_paged_in_session(
        world, source, full_error, features, timings, session,
    );
    let doc_result = doc_result.map(|compiled| compiled.document);
    let doc = match doc_result {
        Ok(d) => d,
        Err(errors) => {
            timings.total_ms = timings.eval_ms
                + timings.introspect_ms
                + timings.expand_context_ms
                + timings.layout_ms
                + timings.shape_ms;
            return (Err(errors), warnings);
        }
    };
    // **P1468/P1469** — resolve `pages` (precedência CLI > documento >
    // `None`), `standard` (precedência CLI > documento > default) e as
    // interações com `tagged` antes de qualquer resolução de fontes; erro
    // documental aborta aqui, mesmo padrão do erro de anexo duplicado abaixo.
    let (pages, pdf_tags, pdf_standards, pages_diagnostics) =
        match resolve_pdf_pages_tags_and_standards(
            pages_override,
            pdf_tagged_override,
            standard_override,
            &doc.format_options,
        ) {
            Ok(resolved) => resolved,
            Err(errors) => {
                timings.total_ms = timings.eval_ms
                    + timings.introspect_ms
                    + timings.expand_context_ms
                    + timings.layout_ms
                    + timings.shape_ms;
                return (Err(errors), warnings);
            }
        };
    warnings.extend(pages_diagnostics);

    if let Some(diag) = validate_pdf_document(&doc, &pdf_standards) {
        return (Err(vec![diag]), warnings);
    }

    let serialization = resolve_pdf_pretty(pretty_override, &doc.format_options);

    // Passo 146 (ADR-0055 decisão 5): dispatch multi-font.
    // 0 fonts resolvidos → fallback Helvetica.
    // 1 font resolvido → preserva caminho single-font do 140B/141.
    // 2+ fonts resolvidos → multi-font (resource dict com /F1..N).
    let font_combos = collect_fonts_from_doc(&doc, world);
    let resolved = bind_owned_pdf_fonts(&doc, resolve_fonts(&font_combos, world));

    // P667/P671/P836 — gate de instanciação de fontes variáveis.
    if let Some(diag) = super::resources::missing_font_instancer_diagnostic(
        &resolved,
        variable_font_instancer_available,
    ) {
        return (Err(vec![diag]), warnings);
    }

    let t_render = Instant::now();
    // **P980** — caminho oráculo: mesma resolução de fontes, emissão com
    // as transformações de paridade de operador (`export/oracle.rs`).
    // **P1468** — `pages` não é fiado até esta família (scope-out
    // deliberado de `infra/export/mod.md` P1468 — só `export_pdf`/
    // `export_pdf_with_font`/`export_pdf_multifont` ganham variantes
    // `_and_pages`); o `PdfBuilder` do oráculo continua sem filtro de
    // páginas, comportamento anterior preservado.
    let export = if oracle {
        crate::export::export_pdf_oracle_and_serialization(
            &doc,
            &resolved,
            document_id,
            stream_mode,
            pdf_tags,
            serialization,
        )
    } else {
        match resolved.as_slice() {
            [] => {
                let export =
                    export_pdf_with_document_id_and_tags_and_serialization_and_pages_and_standard(
                    &doc,
                    document_id,
                    stream_mode,
                    pdf_tags,
                    serialization,
                    pages.clone(),
                    pdf_standards,
                );
                PdfExport {
                    output: (export.output, 0.0),
                    warnings: export.warnings,
                }
            }
            [single @ ((_, font_variant, variations), bytes)] => {
                // P668 — se a única fonte resolvida for uma VF com eixos
                // não-default, usar o caminho multi-font, que já instancia
                // correctamente (P530/P666). O caminho single-font
                // (`build_cidfont`) não faz instanciação.
                // P836 — eixos fundidos (derivados + explícitos).
                if is_variable_font(bytes)
                    && !merge_explicit_variations(
                        axis_variations_for_font_variant(font_variant),
                        variations,
                    )
                    .is_empty()
                {
                    export_pdf_multifont_and_timings_and_document_id_and_tags_and_serialization_and_pages_and_standard(
                        &doc,
                        std::slice::from_ref(single),
                        document_id,
                        stream_mode,
                        pdf_tags,
                        serialization,
                        pages.clone(),
                        pdf_standards,
                    )
                } else {
                    export_pdf_with_font_and_timings_and_document_id_and_tags_and_serialization_and_pages_and_standard(
                        &doc,
                        bytes,
                        document_id,
                        stream_mode,
                        pdf_tags,
                        serialization,
                        pages.clone(),
                        pdf_standards,
                    )
                }
            }
            many => export_pdf_multifont_and_timings_and_document_id_and_tags_and_serialization_and_pages_and_standard(
                &doc,
                many,
                document_id,
                stream_mode,
                pdf_tags,
                serialization,
                pages.clone(),
                pdf_standards,
            ),
        }
    };
    warnings.extend(export.warnings);
    let (pdf, subset_ms) = export.output;
    timings.subset_ms = subset_ms;
    timings.render_ms = duration_ms(Instant::now().duration_since(t_render)) - subset_ms;
    timings.total_ms = timings.eval_ms
        + timings.introspect_ms
        + timings.expand_context_ms
        + timings.layout_ms
        + timings.shape_ms
        + timings.subset_ms
        + timings.render_ms;

    (Ok(pdf), warnings)
}

/// **P1468** — variante que também recebe a seleção de páginas resolvida
/// (`pages_override`, precedência CLI > documento > `None`, `infra/
/// pipeline.md` P1468). Com instrumentação de tempos.
/// **P1469** — delega `None` para `standard`; comportamento byte-idêntico
/// preservado. Usar a variante `..._and_standard_override` para
/// `--pdf-standard`.
#[doc(hidden)]
#[expect(
    clippy::too_many_arguments,
    reason = "C103: Wrapper público com tempos conserva pages e fornece standard None ao mais completo"
)]
pub fn compile_to_pdf_bytes_with_timings_full_error_and_document_id_with_features_and_tagged_and_pretty_and_pages_override(
    world: &dyn World,
    source: &Source,
    full_error: bool,
    document_id: Option<[u8; 16]>,
    stream_mode: StreamMode,
    pdf_tagged_override: Option<bool>,
    features: typst_core::entities::compiler_features::Features,
    pretty_override: Option<bool>,
    pages_override: Option<PageRanges>,
) -> (Result<Vec<u8>, Vec<SourceDiagnostic>>, Vec<SourceDiagnostic>, Timings) {
    compile_to_pdf_bytes_with_timings_full_error_and_document_id_with_features_and_tagged_and_pretty_and_pages_and_standard_override(
        world,
        source,
        full_error,
        document_id,
        stream_mode,
        pdf_tagged_override,
        features,
        pretty_override,
        pages_override,
        None,
    )
}

/// **P1469** (escopo reduzido — contrato de linguagem) — variante que
/// também recebe o conjunto de standards PDF resolvido (`standard_override`,
/// precedência CLI > documento > `PdfStandards::default()`, `infra/
/// pipeline.md` P1469). Com instrumentação de tempos.
#[doc(hidden)]
#[expect(
    clippy::too_many_arguments,
    reason = "C104: Wrapper público completo com tempos fornece as opções ordinárias e oracle=false ao núcleo"
)]
pub fn compile_to_pdf_bytes_with_timings_full_error_and_document_id_with_features_and_tagged_and_pretty_and_pages_and_standard_override(
    world: &dyn World,
    source: &Source,
    full_error: bool,
    document_id: Option<[u8; 16]>,
    stream_mode: StreamMode,
    pdf_tagged_override: Option<bool>,
    features: typst_core::entities::compiler_features::Features,
    pretty_override: Option<bool>,
    pages_override: Option<PageRanges>,
    standard_override: Option<PdfStandards>,
) -> (Result<Vec<u8>, Vec<SourceDiagnostic>>, Vec<SourceDiagnostic>, Timings) {
    let mut timings = Timings::default();
    let result = compile_to_pdf_bytes_impl(
        world,
        source,
        PdfCompileRequest {
            session: None,
            full_error,
            document_id,
            stream_mode,
            pdf_tagged_override,
            features,
            pretty_override,
            pages_override,
            standard_override,
            oracle: false,
        },
        &mut timings,
    );
    (result.0, result.1, timings)
}

/// **P1467** — variante que preserva a ausência de override de `tagged`/
/// `pretty` até consultar `doc.format_options` (Núcleo
/// `format-option-precedence`). Com instrumentação de tempos.
/// **P1468** — delega `None` para `pages`; comportamento byte-idêntico
/// preservado. Usar a variante `..._and_pages_override` para `--pages`.
#[doc(hidden)]
#[expect(
    clippy::too_many_arguments,
    reason = "C105: Wrapper público com tempos e pretty sem pages delega pages None"
)]
pub fn compile_to_pdf_bytes_with_timings_full_error_and_document_id_with_features_and_tagged_and_pretty_override(
    world: &dyn World,
    source: &Source,
    full_error: bool,
    document_id: Option<[u8; 16]>,
    stream_mode: StreamMode,
    pdf_tagged_override: Option<bool>,
    features: typst_core::entities::compiler_features::Features,
    pretty_override: Option<bool>,
) -> (Result<Vec<u8>, Vec<SourceDiagnostic>>, Vec<SourceDiagnostic>, Timings) {
    compile_to_pdf_bytes_with_timings_full_error_and_document_id_with_features_and_tagged_and_pretty_and_pages_override(
        world,
        source,
        full_error,
        document_id,
        stream_mode,
        pdf_tagged_override,
        features,
        pretty_override,
        None,
    )
}

/// **P1468** — mesma variante sem instrumentação de tempos, com `pages`.
/// **P1469** — delega `None` para `standard`; comportamento byte-idêntico
/// preservado.
#[doc(hidden)]
#[expect(
    clippy::too_many_arguments,
    reason = "C106: Wrapper público sem tempos com pages delega standard None"
)]
pub fn compile_to_pdf_bytes_full_error_and_document_id_with_features_and_tagged_and_pretty_and_pages_override(
    world: &dyn World,
    source: &Source,
    full_error: bool,
    document_id: Option<[u8; 16]>,
    stream_mode: StreamMode,
    pdf_tagged_override: Option<bool>,
    features: typst_core::entities::compiler_features::Features,
    pretty_override: Option<bool>,
    pages_override: Option<PageRanges>,
) -> (Result<Vec<u8>, Vec<SourceDiagnostic>>, Vec<SourceDiagnostic>) {
    compile_to_pdf_bytes_full_error_and_document_id_with_features_and_tagged_and_pretty_and_pages_and_standard_override(
        world,
        source,
        full_error,
        document_id,
        stream_mode,
        pdf_tagged_override,
        features,
        pretty_override,
        pages_override,
        None,
    )
}

/// **P1469** (escopo reduzido — contrato de linguagem) — mesma variante sem
/// instrumentação de tempos, com `standard`.
#[doc(hidden)]
#[expect(
    clippy::too_many_arguments,
    reason = "C107: Wrapper público ordinário completo sem tempos cria Timings local e passa oracle=false"
)]
pub fn compile_to_pdf_bytes_full_error_and_document_id_with_features_and_tagged_and_pretty_and_pages_and_standard_override(
    world: &dyn World,
    source: &Source,
    full_error: bool,
    document_id: Option<[u8; 16]>,
    stream_mode: StreamMode,
    pdf_tagged_override: Option<bool>,
    features: typst_core::entities::compiler_features::Features,
    pretty_override: Option<bool>,
    pages_override: Option<PageRanges>,
    standard_override: Option<PdfStandards>,
) -> (Result<Vec<u8>, Vec<SourceDiagnostic>>, Vec<SourceDiagnostic>) {
    let mut timings = Timings::default();
    compile_to_pdf_bytes_impl(
        world,
        source,
        PdfCompileRequest {
            session: None,
            full_error,
            document_id,
            stream_mode,
            pdf_tagged_override,
            features,
            pretty_override,
            pages_override,
            standard_override,
            oracle: false,
        },
        &mut timings,
    )
}

/// **P1467** — mesma variante sem instrumentação de tempos.
/// **P1468** — delega `None` para `pages`; comportamento byte-idêntico
/// preservado.
#[doc(hidden)]
#[expect(
    clippy::too_many_arguments,
    reason = "C108: Wrapper público sem tempos e sem pages fornece ausência de seleção"
)]
pub fn compile_to_pdf_bytes_full_error_and_document_id_with_features_and_tagged_and_pretty_override(
    world: &dyn World,
    source: &Source,
    full_error: bool,
    document_id: Option<[u8; 16]>,
    stream_mode: StreamMode,
    pdf_tagged_override: Option<bool>,
    features: typst_core::entities::compiler_features::Features,
    pretty_override: Option<bool>,
) -> (Result<Vec<u8>, Vec<SourceDiagnostic>>, Vec<SourceDiagnostic>) {
    compile_to_pdf_bytes_full_error_and_document_id_with_features_and_tagged_and_pretty_and_pages_override(
        world,
        source,
        full_error,
        document_id,
        stream_mode,
        pdf_tagged_override,
        features,
        pretty_override,
        None,
    )
}

/// **P1468** — variante oráculo com `pages_override`. O `PageRanges`
/// resolvido ainda decide o diagnóstico `tagged`+`pages` (documental), mas
/// não filtra o PDF do oráculo — `infra/export/mod.md` P1468 não estende a
/// família `export_pdf_oracle*` (ferramenta de diagnóstico de paridade de
/// operador, `prompts/infra/export/oracle.md`).
/// **P1469** — delega `None` para `standard`; comportamento byte-idêntico
/// preservado (o oráculo também não fia `standard` ao `PdfBuilder` — mesmo
/// scope-out de `pages`).
#[expect(
    clippy::too_many_arguments,
    reason = "C109: Wrapper público oracle com pages fornece standard None; a rota diagnóstica é independente da comum"
)]
pub fn compile_to_pdf_bytes_oracle_with_features_and_tagged_and_pretty_and_pages_override(
    world: &dyn World,
    source: &Source,
    full_error: bool,
    document_id: Option<[u8; 16]>,
    stream_mode: StreamMode,
    pdf_tagged_override: Option<bool>,
    features: typst_core::entities::compiler_features::Features,
    pretty_override: Option<bool>,
    pages_override: Option<PageRanges>,
) -> (Result<Vec<u8>, Vec<SourceDiagnostic>>, Vec<SourceDiagnostic>) {
    compile_to_pdf_bytes_oracle_with_features_and_tagged_and_pretty_and_pages_and_standard_override(
        world,
        source,
        full_error,
        document_id,
        stream_mode,
        pdf_tagged_override,
        features,
        pretty_override,
        pages_override,
        None,
    )
}

/// **P1469** (escopo reduzido — contrato de linguagem) — variante oráculo
/// com `standard_override`.
#[expect(
    clippy::too_many_arguments,
    reason = "C110: Wrapper público oracle completo fornece oracle=true e Timings local"
)]
pub fn compile_to_pdf_bytes_oracle_with_features_and_tagged_and_pretty_and_pages_and_standard_override(
    world: &dyn World,
    source: &Source,
    full_error: bool,
    document_id: Option<[u8; 16]>,
    stream_mode: StreamMode,
    pdf_tagged_override: Option<bool>,
    features: typst_core::entities::compiler_features::Features,
    pretty_override: Option<bool>,
    pages_override: Option<PageRanges>,
    standard_override: Option<PdfStandards>,
) -> (Result<Vec<u8>, Vec<SourceDiagnostic>>, Vec<SourceDiagnostic>) {
    let mut timings = Timings::default();
    compile_to_pdf_bytes_impl(
        world,
        source,
        PdfCompileRequest {
            session: None,
            full_error,
            document_id,
            stream_mode,
            pdf_tagged_override,
            features,
            pretty_override,
            pages_override,
            standard_override,
            oracle: true,
        },
        &mut timings,
    )
}

/// **P1467** — variante oráculo (`export/oracle.rs`) que preserva a ausência
/// de override de `tagged`/`pretty` até consultar `doc.format_options`.
/// **P1468** — delega `None` para `pages`; comportamento byte-idêntico
/// preservado.
#[expect(
    clippy::too_many_arguments,
    reason = "C111: Wrapper público oracle sem pages fornece pages None"
)]
pub fn compile_to_pdf_bytes_oracle_with_features_and_tagged_and_pretty_override(
    world: &dyn World,
    source: &Source,
    full_error: bool,
    document_id: Option<[u8; 16]>,
    stream_mode: StreamMode,
    pdf_tagged_override: Option<bool>,
    features: typst_core::entities::compiler_features::Features,
    pretty_override: Option<bool>,
) -> (Result<Vec<u8>, Vec<SourceDiagnostic>>, Vec<SourceDiagnostic>) {
    compile_to_pdf_bytes_oracle_with_features_and_tagged_and_pretty_and_pages_override(
        world,
        source,
        full_error,
        document_id,
        stream_mode,
        pdf_tagged_override,
        features,
        pretty_override,
        None,
    )
}

#[doc(hidden)]
pub fn compile_to_pdf_bytes_full_error(
    world: &dyn World,
    source: &Source,
    full_error: bool,
    stream_mode: StreamMode,
    pdf_tags: PdfTags,
) -> (Result<Vec<u8>, Vec<SourceDiagnostic>>, Vec<SourceDiagnostic>) {
    compile_to_pdf_bytes_full_error_and_document_id(
        world,
        source,
        full_error,
        None,
        stream_mode,
        pdf_tags,
    )
}

/// **P617** — variant com `DocumentID` externo.
#[doc(hidden)]
pub fn compile_to_pdf_bytes_full_error_and_document_id(
    world: &dyn World,
    source: &Source,
    full_error: bool,
    document_id: Option<[u8; 16]>,
    stream_mode: StreamMode,
    pdf_tags: PdfTags,
) -> (Result<Vec<u8>, Vec<SourceDiagnostic>>, Vec<SourceDiagnostic>) {
    compile_to_pdf_bytes_full_error_and_document_id_with_features(
        world,
        source,
        full_error,
        document_id,
        stream_mode,
        pdf_tags,
        typst_core::entities::compiler_features::Features::default(),
    )
}

#[doc(hidden)]
pub fn compile_to_pdf_bytes_full_error_and_document_id_with_features(
    world: &dyn World,
    source: &Source,
    full_error: bool,
    document_id: Option<[u8; 16]>,
    stream_mode: StreamMode,
    pdf_tags: PdfTags,
    features: typst_core::entities::compiler_features::Features,
) -> (Result<Vec<u8>, Vec<SourceDiagnostic>>, Vec<SourceDiagnostic>) {
    compile_to_pdf_bytes_full_error_and_document_id_with_features_and_serialization(
        world,
        source,
        full_error,
        document_id,
        stream_mode,
        pdf_tags,
        features,
        PdfSerializationMode::Compact,
    )
}

#[doc(hidden)]
#[expect(
    clippy::too_many_arguments,
    reason = "C112: Wrapper público sem tempos transforma tags/serialization explícitos em Some para o núcleo com precedência documental"
)]
pub fn compile_to_pdf_bytes_full_error_and_document_id_with_features_and_serialization(
    world: &dyn World,
    source: &Source,
    full_error: bool,
    document_id: Option<[u8; 16]>,
    stream_mode: StreamMode,
    pdf_tags: PdfTags,
    features: typst_core::entities::compiler_features::Features,
    serialization: PdfSerializationMode,
) -> (Result<Vec<u8>, Vec<SourceDiagnostic>>, Vec<SourceDiagnostic>) {
    compile_to_pdf_bytes_full_error_and_document_id_with_features_and_tagged_and_pretty_override(
        world,
        source,
        full_error,
        document_id,
        stream_mode,
        Some(matches!(pdf_tags, PdfTags::Enabled)),
        features,
        Some(matches!(serialization, PdfSerializationMode::Pretty)),
    )
}

/// **P980** — entrada do oráculo de paridade de operador (diagnóstico;
/// flag CLI `--oracle-pdf`). Idêntica a
/// `compile_to_pdf_bytes_full_error_and_document_id` mas com as
/// transformações de `export/oracle.rs` nos content streams.
/// `prompts/infra/export/oracle.md`.
pub fn compile_to_pdf_bytes_oracle(
    world: &dyn World,
    source: &Source,
    full_error: bool,
    document_id: Option<[u8; 16]>,
    stream_mode: StreamMode,
    pdf_tags: PdfTags,
) -> (Result<Vec<u8>, Vec<SourceDiagnostic>>, Vec<SourceDiagnostic>) {
    compile_to_pdf_bytes_oracle_with_features(
        world,
        source,
        full_error,
        document_id,
        stream_mode,
        pdf_tags,
        typst_core::entities::compiler_features::Features::default(),
    )
}

pub fn compile_to_pdf_bytes_oracle_with_features(
    world: &dyn World,
    source: &Source,
    full_error: bool,
    document_id: Option<[u8; 16]>,
    stream_mode: StreamMode,
    pdf_tags: PdfTags,
    features: typst_core::entities::compiler_features::Features,
) -> (Result<Vec<u8>, Vec<SourceDiagnostic>>, Vec<SourceDiagnostic>) {
    compile_to_pdf_bytes_oracle_with_features_and_serialization(
        world,
        source,
        full_error,
        document_id,
        stream_mode,
        pdf_tags,
        features,
        PdfSerializationMode::Compact,
    )
}

#[expect(
    clippy::too_many_arguments,
    reason = "C113: Wrapper público oracle com serialization conserva as conversões explícitas e a seleção da rota diagnóstica, sem antecipar resolução documental"
)]
pub fn compile_to_pdf_bytes_oracle_with_features_and_serialization(
    world: &dyn World,
    source: &Source,
    full_error: bool,
    document_id: Option<[u8; 16]>,
    stream_mode: StreamMode,
    pdf_tags: PdfTags,
    features: typst_core::entities::compiler_features::Features,
    serialization: PdfSerializationMode,
) -> (Result<Vec<u8>, Vec<SourceDiagnostic>>, Vec<SourceDiagnostic>) {
    compile_to_pdf_bytes_oracle_with_features_and_tagged_and_pretty_override(
        world,
        source,
        full_error,
        document_id,
        stream_mode,
        Some(matches!(pdf_tags, PdfTags::Enabled)),
        features,
        Some(matches!(serialization, PdfSerializationMode::Pretty)),
    )
}

// Transfer the complete font table at this PDF pipeline boundary.
fn bind_owned_pdf_fonts(doc: &PagedDocument, supplied: Vec<FontKey>) -> Vec<FontKey> {
    // Keep the established allocation pattern for the single-font path.
    if supplied.len() <= 1 {
        return crate::export::font_binding::bind_document(doc, &supplied).into_owned();
    }
    match crate::export::font_binding::bind_document(doc, &supplied) {
        std::borrow::Cow::Borrowed(_) => supplied,
        std::borrow::Cow::Owned(complete) => complete,
    }
}

#[cfg(test)]
mod font_buffer_transfer_tests {
    use super::*;
    use typst_core::entities::{
        content::Content,
        layout_types::{Page, Point, Pt, TextStyle},
        world_types::Font,
    };

    fn key() -> (FontList, FontVariant, FontVariations) {
        (
            FontList::single("test".into()),
            FontVariant::default(),
            FontVariations::default(),
        )
    }

    #[test]
    fn complete_pdf_font_table_transfers_existing_buffer() {
        let supplied = vec![(key(), vec![1, 2, 3, 4]), (key(), vec![5, 6, 7, 8])];
        let pointer = supplied[0].1.as_ptr();
        let second_pointer = supplied[1].1.as_ptr();
        let doc = PagedDocument::new(vec![]);
        let result = bind_owned_pdf_fonts(&doc, supplied);
        assert_eq!(result[0].1, vec![1, 2, 3, 4]);
        assert_eq!(
            result[0].1.as_ptr(),
            pointer,
            "complete plural buffers must be transferred"
        );
        assert_eq!(result[1].1.as_ptr(), second_pointer);
        assert!(bind_owned_pdf_fonts(&doc, vec![]).is_empty());
    }

    #[test]
    fn missing_shaped_face_keeps_original_and_appends_actual_bytes() {
        let style = TextStyle { font: Some(key().0), ..Default::default() };
        let page = Page {
            width: 150.,
            height: 80.,
            logical_number: 1,
            numbering: None,
            supplement: Content::Empty,
            bleed: Default::default(),
            fill: Default::default(),
            background: vec![],
            foreground: vec![],
            items: vec![FrameItem::TextShaped {
                pos: Point { x: Pt(20.), y: Pt(40.) },
                glyphs: vec![].into(),
                style,
                text: "face".into(),
                units_per_em: 1000,
                font: Some(Font::from_data(vec![5, 6, 7])),
                bidi: None,
            }],
        };
        let result = bind_owned_pdf_fonts(
            &PagedDocument::new(vec![page]),
            vec![(key(), vec![1, 2, 3])],
        );
        assert_eq!(result.len(), 2);
        assert_eq!(result[0], (key(), vec![1, 2, 3]));
        assert_eq!(result[1], (key(), vec![5, 6, 7]));
    }
}

/// Explicit laboratory retention across PDF compilations.
#[derive(Default)]
pub struct PdfCompileSession {
    pub shaping: crate::shaper::ShapeSession,
    pub evaluation: typst_core::compiler::eval::subtree_session::SubtreeSession,
    pub paragraphs: typst_core::compiler::layout::paragraph_session::ParagraphSession,
}
impl PdfCompileSession {
    pub fn new() -> Self {
        Self::default()
    }
}
/// Experimental explicit watcher options; preserves existing PDF precedence.
pub struct PdfSessionOptions {
    pub full_error: bool,
    pub document_id: Option<[u8; 16]>,
    pub stream_mode: StreamMode,
    pub pdf_tagged_override: Option<bool>,
    pub features: typst_core::entities::compiler_features::Features,
    pub pretty_override: Option<bool>,
    pub pages_override: Option<PageRanges>,
    pub standard_override: Option<PdfStandards>,
}

/// Compile with caller-owned evaluation and paragraph retention.
pub fn compile_pdf_in_session(
    world: &dyn World,
    source: &Source,
    options: PdfSessionOptions,
    session: &PdfCompileSession,
) -> (Result<Vec<u8>, Vec<SourceDiagnostic>>, Vec<SourceDiagnostic>, Timings) {
    let mut timings = Timings::default();
    let result = compile_to_pdf_bytes_impl(
        world,
        source,
        PdfCompileRequest {
            full_error: options.full_error,
            document_id: options.document_id,
            stream_mode: options.stream_mode,
            pdf_tagged_override: options.pdf_tagged_override,
            features: options.features,
            pretty_override: options.pretty_override,
            pages_override: options.pages_override,
            standard_override: options.standard_override,
            oracle: false,
            session: Some(session),
        },
        &mut timings,
    );
    (result.0, result.1, timings)
}

#[cfg(test)]
mod shaping_products_pipeline_tests {
    use super::*;
    use crate::world::{FontCatalogSession, SystemWorld};
    use std::sync::Arc;
    use typst_core::contracts::world::World;
    fn exercise(body: &str) {
        let fonts = Arc::new(FontCatalogSession::new());
        let session = PdfCompileSession::new();
        let options = || PdfSessionOptions {
            full_error: false,
            document_id: Some([7; 16]),
            stream_mode: StreamMode::Verbose,
            pdf_tagged_override: Some(false),
            features: Default::default(),
            pretty_override: None,
            pages_override: None,
            standard_override: None,
        };
        for i in 0..2 {
            let world = SystemWorld::for_stdin(
                ".",
                format!("#set text(font: \"Libertinus Serif\")\n{body}\n\nTail {i}"),
            )
            .with_font_catalog_session(fonts.clone(), &[]);
            let source = world.source(world.main()).unwrap();
            let before = session.shaping.stats();
            let (result, warnings, _) =
                compile_pdf_in_session(&world, &source, options(), &session);
            assert!(result.is_ok(), "{result:?}");
            assert!(warnings.is_empty(), "{warnings:?}");
            let after = session.shaping.stats();
            assert!(
                after.1 > 0,
                "full compilation did not publish any complete shaping product"
            );
            if i > 0 {
                assert!(
                    after.0 > before.0,
                    "fresh World did not reuse unchanged shaping products"
                );
            }
        }
    }
    #[test]
    fn shaping_products_pipeline_ordinary_reuses_across_fresh_worlds() {
        exercise("#for i in range(3) [Office paragraph #i.\n\n]");
    }
    #[test]
    fn shaping_products_pipeline_outline_reuses_across_fresh_worlds() {
        exercise("#outline()\n= First\n#lorem(20)\n= Second\n#lorem(20)");
    }
}

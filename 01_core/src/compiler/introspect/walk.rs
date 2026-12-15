//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/introspect/walk.md
//! @prompt-hash 01aa0d92
//! @layer L1
//! @updated 2026-10-17

use super::*;

fn take_enclosing_end(tags: &mut Vec<Tag>, start: usize) -> Option<Tag> {
    let encloses = tags.len() > start + 1
        && matches!(
            (tags.get(start), tags.last()),
            (Some(Tag::Start(first, _)), Some(Tag::End(last, _))) if first == last
        );
    if encloses {
        tags.pop()
    } else {
        None
    }
}

fn context_marker(content: &Content) -> bool {
    let content = content.source_body();
    if let Content::Located(located) = content {
        matches!(located.body.source_body(), Content::ContextBlock(_))
    } else {
        matches!(content, Content::ContextBlock(_))
    }
}

/// Sub-stores populated directamente durante walk via
/// `populate_intr_from_tag_start` no momento de cada `Tag::Start`
/// emission. Pipeline simplificado: walk → return; eliminado etapa
/// `from_tags::from_tags` post-walk (excepto Funcs deferred).
///
/// **P190G (M6 categoria Labels & TOC)**: walk fn ganha
/// `auto_label_counter: &mut usize` parameter (Opção α `.D`).
/// Substitui field `CounterStateLegacy::auto_label_counter`
/// eliminado em P190G. Walk-internal counter para gerar IDs únicas
/// auto-toc-{n} per Heading; incrementado por walk arm Heading;
/// lido por helpers `compute_heading_auto_toc` (P191B) +
/// `compute_heading_for_toc` (P200B).
///
/// **P190I (M6 fechado)**: walk fn drop parameter `state: &mut
/// CounterStateLegacy` — struct eliminada. Walk fn ganha parameter
/// `lang: Option<&Lang>` (substitui `state.lang` lido por walk arm
/// Labelled per P191C Opção β). Net signature: 7 parameters
/// (mantém-se).
/// Locatable elements parity (2026-12-04): first Location of the band that
/// numbers derived occurrences, disjoint from every `Locator` allocation the
/// walk and layout make for ordinary occurrences.
const DERIVED_OCCURRENCE_BASE: u128 = 1 << 63;

/// Whether `location` numbers a derived occurrence (see
/// `record_derived_occurrence`). Such a Location is never reserved by a
/// `Locator`.
pub(crate) fn is_derived_occurrence(location: Location) -> bool {
    location.as_u128() >= DERIVED_OCCURRENCE_BASE
}

fn derived_location(host: Location, slot: usize) -> Option<Location> {
    let slot = u32::try_from(slot).ok().filter(|slot| *slot < 1 << 24)?;
    (host.as_u128() < 1 << 39).then(|| {
        Location::from_raw(
            DERIVED_OCCURRENCE_BASE | (host.as_u128() << 24) | u128::from(slot),
        )
    })
}

/// Records an occurrence vanilla realizes from `host` (term `strong`,
/// `figure.caption`, `footnote.entry`) at the current point of document
/// order. It takes no Locator step, so ordinary occurrences keep the Location
/// the layout assigns them; its position is the host's. The Location is a
/// function of the host and of `slot` (caption 0, entry 1, term item `2 + i`),
/// so every introspection that sees the same host derives the same identity.
pub(super) fn record_derived_occurrence(
    intr: &mut TagIntrospector,
    content: Content,
    fields: Option<indexmap::IndexMap<ecow::EcoString, Value, rustc_hash::FxBuildHasher>>,
    host: Option<Location>,
    slot: usize,
) {
    let Some(host) = host else { return };
    let Some(location) = derived_location(host, slot) else { return };
    intr.counters.observe_location(location);
    intr.state.observe_location(location);
    intr.derived_hosts.insert(location, host);
    intr.elements.insert(
        location,
        crate::entities::value::IntrospectedContent::new(content, fields),
    );
}

/// Locatable elements parity (2026-12-04): occurrences that became
/// locatable with this package and that an equation lays out externally.
pub(super) fn laid_out_by_math(content: &Content) -> bool {
    matches!(
        content,
        Content::Label(_)
            | Content::Title(_)
            | Content::Raw(_)
            | Content::Link(_)
            | Content::Ref(_)
            | Content::Image(_)
            | Content::PdfAttach(_)
            | Content::Divider(_)
            | Content::Terms(_)
            | Content::Quote(_)
            | Content::Underline(_)
            | Content::Strike(_)
            | Content::Overline(_)
    ) || matches!(content, Content::Styled(styled) if styled.styles.delta().highlight.is_some())
}

/// The term item under transparent carriers, if `content` is one.
fn term_item(
    content: &Content,
) -> Option<&crate::entities::elements::term_item::TermItemElem> {
    match content {
        Content::TermItem(e) => Some(e),
        Content::Source(e) => term_item(&e.body),
        Content::Located(e) => term_item(&e.body),
        Content::ShowRecipe(e) => term_item(&e.body),
        Content::Styled(e) => term_item(&e.body),
        Content::Label(e) => term_item(&e.body),
        Content::Realized(e) => term_item(&e.visual),
        Content::Empty
        | Content::Text(_)
        | Content::Space
        | Content::SpaceFromNewline
        | Content::Parbreak
        | Content::Sequence(_)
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
        | Content::Equation(_)
        | Content::MathSequence(_)
        | Content::Symbol(_)
        | Content::MathIdent(_)
        | Content::MathText(_)
        | Content::MathFrac(_)
        | Content::MathAttach(_)
        | Content::MathPrimes(_)
        | Content::MathRoot(_)
        | Content::MathStretch(_)
        | Content::MathDelimited(_)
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

pub(crate) fn reserve_locations(content: &Content, locator: &mut Locator) {
    if let Some(child) =
        crate::compiler::realize::reference_supplements::prepared_reference_supplement(
            content,
        )
    {
        reserve_locations(child, locator);
        return;
    }
    match content {
        Content::Source(e) => return reserve_locations(&e.body, locator),
        Content::Located(e) => {
            reserve_locations(&e.body, locator);
            locator.observe(e.location);
            return;
        }
        Content::Realized(e) => {
            reserve_locations(&e.visual, locator);
            reserve_locations(&e.original, locator);
            return;
        }
        Content::ShowRecipe(e) => return reserve_locations(&e.body, locator),
        Content::Styled(e) => return reserve_locations(&e.body, locator),
        Content::Sequence(parts) | Content::MathSequence(parts) => {
            for part in parts.iter() {
                reserve_locations(part, locator);
            }
            return;
        }
        Content::Table(e) => {
            if let Some(resolved) = &e.resolved {
                for cell in &resolved.cells {
                    reserve_locations(cell, locator);
                }
            } else if let Some(items) = &e.items {
                for item in items {
                    reserve_locations(item, locator);
                }
            } else {
                for child in &e.children {
                    reserve_locations(child, locator);
                }
                if let Some(header) = &e.header {
                    reserve_locations(header, locator);
                }
                if let Some(footer) = &e.footer {
                    reserve_locations(footer, locator);
                }
            }
            if let Some(caption) = &e.caption {
                reserve_locations(caption, locator);
            }
            return;
        }
        Content::TableCell(e) => {
            return reserve_locations(e.visual(), locator);
        }
        Content::Empty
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
        | Content::Equation(_)
        | Content::Symbol(_)
        | Content::MathIdent(_)
        | Content::MathText(_)
        | Content::MathFrac(_)
        | Content::MathAttach(_)
        | Content::MathPrimes(_)
        | Content::MathRoot(_)
        | Content::MathStretch(_)
        | Content::MathDelimited(_)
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
        | Content::Repeat(_)
        | Content::Columns(_)
        | Content::Metadata(_)
        | Content::State(_)
        | Content::StateUpdate(_)
        | Content::StateDisplay(_)
        | Content::CounterDisplayCallback(_)
        | Content::ContextBlock(_)
        | Content::Dynamic(_) => {}
    }
    let _ = content.map_content(&mut |node| {
        match node {
            Content::Located(e) => locator.observe(e.location),
            Content::Source(e) => reserve_locations(&e.body, locator),
            Content::Realized(e) => reserve_locations(&e.original, locator),
            Content::ShowRecipe(_)
            | Content::Empty
            | Content::Text(_)
            | Content::Space
            | Content::SpaceFromNewline
            | Content::Parbreak
            | Content::Sequence(_)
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
            | Content::Equation(_)
            | Content::MathSequence(_)
            | Content::Symbol(_)
            | Content::MathIdent(_)
            | Content::MathText(_)
            | Content::MathFrac(_)
            | Content::MathAttach(_)
            | Content::MathPrimes(_)
            | Content::MathRoot(_)
            | Content::MathStretch(_)
            | Content::MathDelimited(_)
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
            | Content::Styled(_)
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
            | Content::Dynamic(_) => {}
        }
        Ok(None)
    });
}

#[expect(
    clippy::too_many_arguments,
    reason = "C007: Travessia pura recebe os acumuladores mutáveis da compilação e o contexto lexical por empréstimo"
)]
pub(crate) fn walk(
    content: &Content,
    locator: &mut Locator,
    tags: &mut Vec<Tag>,
    intr: &mut TagIntrospector,
    auto_label_counter: &mut usize,
    lang: Option<&crate::entities::lang::Lang>,
    // P363 (F-5a, introspect-chain): a chain léxica threaded no walk. Empurrada
    // ao descer num `Content::Styled` (espelho de `layout/mod.rs:1248`), carrega o
    // gate de numbering (`X.numbering`) para o introspect ler de UMA fonte só (a
    // chain) no de-bake (P364). **Aditivo aqui** — usada pelo push em `Styled` e
    // pela probe `#[cfg(test)]` no arm Heading; os reads de gate continuam no campo
    // assado até o P364. Separação gate-vs-número: NÃO toca o contador (P335).
    chain: &StyleChain,
    label_from_parent: Option<&Label>,
) {
    walk_at(
        content,
        locator,
        tags,
        intr,
        auto_label_counter,
        lang,
        chain,
        label_from_parent,
        None,
        RootVisit::Full,
        false,
    );
}

fn present_attachments(
    e: &crate::entities::elements::math_attach::MathAttachElem,
) -> impl Iterator<Item = &Content> {
    use crate::entities::elements::math_attach::MathAttachSlot;
    [&e.t, &e.b, &e.tl, &e.bl, &e.tr, &e.br]
        .into_iter()
        .filter_map(|slot| match slot {
            MathAttachSlot::Present(child) => Some(child),
            MathAttachSlot::Omitted | MathAttachSlot::ExplicitNone => None,
        })
}

/// Borrowed operational scope; never stored in the semantic introspector.
#[derive(Clone, Copy)]
pub(super) struct TraversalEnvironment<'a> {
    pub(super) lang: Option<&'a crate::entities::lang::Lang>,
    pub(super) chain: &'a StyleChain,
    pub(super) math: bool,
    pub(super) root_visit: RootVisit,
}

/// Scope belongs to the actual typed parent, independently of Locations/paint.
pub(super) fn child_math_scope(content: &Content, math: bool) -> bool {
    match content {
        Content::Equation(_) => true,
        Content::Block(_)
        | Content::Boxed(_)
        | Content::Columns(_)
        | Content::EnumItem(_)
        | Content::Figure(_)
        | Content::Footnote(_)
        | Content::Grid(_)
        | Content::Heading(_)
        | Content::ListItem(_)
        | Content::Pad(_)
        | Content::Par { .. }
        | Content::Place(_)
        | Content::Repeat(_)
        | Content::Stack(_)
        | Content::Table(_)
        | Content::TermItem(_)
        | Content::Terms(_)
        | Content::Title(_)
        | Content::Transform(_) => false,
        Content::Quote(quote) => !quote.block && math,
        Content::Align(_)
        | Content::Asset { .. }
        | Content::Bibliography(_)
        | Content::Cite(_)
        | Content::Colbreak(_)
        | Content::ContextBlock(_)
        | Content::CounterDisplay(_)
        | Content::CounterDisplayCallback(_)
        | Content::CounterUpdate(_)
        | Content::Curve(_)
        | Content::Divider(_)
        | Content::Document { .. }
        | Content::Dynamic(_)
        | Content::Emph(_)
        | Content::Empty
        | Content::FigureCaption(_)
        | Content::Flush(_)
        | Content::FootnoteEntry(_)
        | Content::GridCell(_)
        | Content::GridFooter(_)
        | Content::GridHLine(_)
        | Content::GridHeader(_)
        | Content::GridVLine(_)
        | Content::HSpace(_)
        | Content::Hide(_)
        | Content::HtmlElem(_)
        | Content::HtmlFrame(_)
        | Content::Image(_)
        | Content::Label(_)
        | Content::Linebreak(_)
        | Content::Link(_)
        | Content::Located(_)
        | Content::MathAccent(_)
        | Content::MathAlignPoint(_)
        | Content::MathAttach(_)
        | Content::MathCancel(_)
        | Content::MathCases(_)
        | Content::MathClassOverride(_)
        | Content::MathDelimited(_)
        | Content::MathFrac(_)
        | Content::MathIdent(_)
        | Content::MathLimitsOverride(_)
        | Content::MathLr(_)
        | Content::MathMatrix(_)
        | Content::MathMid(_)
        | Content::MathOp(_)
        | Content::MathOverbrace(_)
        | Content::MathOverbracket(_)
        | Content::MathOverline(_)
        | Content::MathOverparen(_)
        | Content::MathOvershell(_)
        | Content::MathPrimes(_)
        | Content::MathRoot(_)
        | Content::MathSequence(_)
        | Content::MathStretch(_)
        | Content::MathStyled(_)
        | Content::MathText(_)
        | Content::MathUnderbrace(_)
        | Content::MathUnderbracket(_)
        | Content::MathUnderline(_)
        | Content::MathUnderover(_)
        | Content::MathUnderparen(_)
        | Content::MathUndershell(_)
        | Content::MathVec(_)
        | Content::Metadata(_)
        | Content::Outline(_)
        | Content::OutlineEntry(_)
        | Content::Overline(_)
        | Content::PageRun(_)
        | Content::Pagebreak(_)
        | Content::Parbreak
        | Content::PdfArtifact(_)
        | Content::PdfAttach(_)
        | Content::Raw(_)
        | Content::Realized(_)
        | Content::Ref(_)
        | Content::Sequence(_)
        | Content::SetPage(_)
        | Content::Shape(_)
        | Content::ShowRecipe(_)
        | Content::SmallCaps { .. }
        | Content::SmartQuote(_)
        | Content::Source(_)
        | Content::Space
        | Content::SpaceFromNewline
        | Content::State(_)
        | Content::StateDisplay(_)
        | Content::StateUpdate(_)
        | Content::Strike(_)
        | Content::Strong(_)
        | Content::Styled(_)
        | Content::Symbol(_)
        | Content::TableCell(_)
        | Content::TableFooter(_)
        | Content::TableHLine(_)
        | Content::TableHeader(_)
        | Content::TableVLine(_)
        | Content::Text(_)
        | Content::Underline(_)
        | Content::VSpace(_) => math,
    }
}

pub(super) fn carries_root(content: &Content) -> bool {
    if let Content::Styled(styled) = content {
        styled.styles.delta().highlight.is_none()
    } else {
        matches!(
            content,
            Content::Source(_)
                | Content::Located(_)
                | Content::ShowRecipe(_)
                | Content::Realized(_)
                | Content::Label(_)
        )
    }
}

fn carried_body(content: &Content) -> Option<&Content> {
    if let Content::Source(e) = content {
        Some(&e.body)
    } else if let Content::Located(e) = content {
        Some(&e.body)
    } else if let Content::ShowRecipe(e) = content {
        Some(&e.body)
    } else if let Content::Label(e) = content {
        Some(&e.body)
    } else if let (Content::Styled(e), true) = (content, carries_root(content)) {
        Some(&e.body)
    } else {
        None
    }
}

fn occurrence_root(mut content: &Content) -> &Content {
    while let Some(body) = carried_body(content) {
        if super::locatable::label_owns_location(content) {
            break;
        }
        content = body;
    }
    content.source_body()
}

pub(super) fn is_occurrence(content: &Content) -> bool {
    do_extract_payload(occurrence_root(content)).is_some()
}

pub(crate) fn copied_note(original: &Content, visual: &Content) -> Option<Location> {
    if !matches!(occurrence_root(original), Content::Footnote(_)) {
        return None;
    }
    let mut carrier = Some(original);
    let mut location = None;
    while let Some(content) = carrier {
        if let Content::Located(e) = content {
            location = Some(e.location);
        }
        carrier = carried_body(content);
    }
    let mut copied = false;
    let _ = visual.map_content_pre(&mut |node| {
        if let Content::Located(e) = node {
            copied |= Some(e.location) == location
                && matches!(occurrence_root(&e.body), Content::Footnote(_));
        }
        Ok(None)
    });
    location.filter(|_| copied)
}

pub(super) fn uncopied_note(shown: &crate::entities::content::RealizedContent) -> bool {
    matches!(occurrence_root(&shown.original), Content::Footnote(_))
        && copied_note(&shown.original, &shown.visual).is_none()
}

pub(super) fn is_equation_root(mut content: &Content) -> bool {
    loop {
        content = content.source_body();
        match content {
            Content::Located(e) => content = &e.body,
            Content::Styled(e) => content = &e.body,
            Content::ShowRecipe(e) => content = &e.body,
            Content::Realized(e) => content = &e.original,
            Content::Equation(_) => return true,
            Content::Align(_)
            | Content::Asset { .. }
            | Content::Bibliography(_)
            | Content::Block(_)
            | Content::Boxed(_)
            | Content::Cite(_)
            | Content::Colbreak(_)
            | Content::Columns(_)
            | Content::ContextBlock(_)
            | Content::CounterDisplay(_)
            | Content::CounterDisplayCallback(_)
            | Content::CounterUpdate(_)
            | Content::Curve(_)
            | Content::Divider(_)
            | Content::Document { .. }
            | Content::Dynamic(_)
            | Content::Emph(_)
            | Content::Empty
            | Content::EnumItem(_)
            | Content::Figure(_)
            | Content::FigureCaption(_)
            | Content::Flush(_)
            | Content::Footnote(_)
            | Content::FootnoteEntry(_)
            | Content::Grid(_)
            | Content::GridCell(_)
            | Content::GridFooter(_)
            | Content::GridHLine(_)
            | Content::GridHeader(_)
            | Content::GridVLine(_)
            | Content::HSpace(_)
            | Content::Heading(_)
            | Content::Hide(_)
            | Content::HtmlElem(_)
            | Content::HtmlFrame(_)
            | Content::Image(_)
            | Content::Label(_)
            | Content::Linebreak(_)
            | Content::Link(_)
            | Content::ListItem(_)
            | Content::MathAccent(_)
            | Content::MathAlignPoint(_)
            | Content::MathAttach(_)
            | Content::MathCancel(_)
            | Content::MathCases(_)
            | Content::MathClassOverride(_)
            | Content::MathDelimited(_)
            | Content::MathFrac(_)
            | Content::MathIdent(_)
            | Content::MathLimitsOverride(_)
            | Content::MathLr(_)
            | Content::MathMatrix(_)
            | Content::MathMid(_)
            | Content::MathOp(_)
            | Content::MathOverbrace(_)
            | Content::MathOverbracket(_)
            | Content::MathOverline(_)
            | Content::MathOverparen(_)
            | Content::MathOvershell(_)
            | Content::MathPrimes(_)
            | Content::MathRoot(_)
            | Content::MathSequence(_)
            | Content::MathStretch(_)
            | Content::MathStyled(_)
            | Content::MathText(_)
            | Content::MathUnderbrace(_)
            | Content::MathUnderbracket(_)
            | Content::MathUnderline(_)
            | Content::MathUnderover(_)
            | Content::MathUnderparen(_)
            | Content::MathUndershell(_)
            | Content::MathVec(_)
            | Content::Metadata(_)
            | Content::Outline(_)
            | Content::OutlineEntry(_)
            | Content::Overline(_)
            | Content::Pad(_)
            | Content::PageRun(_)
            | Content::Pagebreak(_)
            | Content::Par { .. }
            | Content::Parbreak
            | Content::PdfArtifact(_)
            | Content::PdfAttach(_)
            | Content::Place(_)
            | Content::Quote(_)
            | Content::Raw(_)
            | Content::Ref(_)
            | Content::Repeat(_)
            | Content::Sequence(_)
            | Content::SetPage(_)
            | Content::Shape(_)
            | Content::SmallCaps { .. }
            | Content::SmartQuote(_)
            | Content::Source(_)
            | Content::Space
            | Content::SpaceFromNewline
            | Content::Stack(_)
            | Content::State(_)
            | Content::StateDisplay(_)
            | Content::StateUpdate(_)
            | Content::Strike(_)
            | Content::Strong(_)
            | Content::Symbol(_)
            | Content::Table(_)
            | Content::TableCell(_)
            | Content::TableFooter(_)
            | Content::TableHLine(_)
            | Content::TableHeader(_)
            | Content::TableVLine(_)
            | Content::TermItem(_)
            | Content::Terms(_)
            | Content::Text(_)
            | Content::Title(_)
            | Content::Transform(_)
            | Content::Underline(_)
            | Content::VSpace(_) => return false,
        }
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum RootVisit {
    Full,
    OriginalOnly,
    ChildrenOnly,
    PlannedRootOnly,
}

const PARAGRAPH_OCCURRENCE_BASE: u128 = 1 << 64;

pub(crate) fn is_paragraph_occurrence(location: Location) -> bool {
    location.as_u128() >= PARAGRAPH_OCCURRENCE_BASE
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ParagraphLead {
    Inline,
    Break,
    Neutral,
}

enum ParagraphRole<'a> {
    Structure(&'a Content),
    Sequence(&'a [Content]),
    Wrapper(&'a Content),
    Leaf(ParagraphLead),
}

fn paragraph_role(content: &Content) -> ParagraphRole<'_> {
    use ParagraphLead::{Break, Inline, Neutral};
    use ParagraphRole::{Leaf, Sequence, Structure, Wrapper};
    match content {
        Content::Source(e) => Structure(&e.body),
        Content::ShowRecipe(e) => Structure(&e.body),
        Content::Styled(e) if e.styles.delta().highlight.is_none() => Structure(&e.body),
        Content::Styled(e) => Wrapper(&e.body),
        Content::Sequence(parts) => Sequence(parts),
        Content::Located(e) => Wrapper(&e.body),
        Content::Realized(e) => Wrapper(&e.visual),
        Content::Label(e) => Wrapper(&e.body),
        Content::Strong(e) => Wrapper(&e.body),
        Content::Emph(e) => Wrapper(&e.body),
        Content::Link(e) => Wrapper(&e.body),
        Content::Underline(e) => Wrapper(&e.body),
        Content::Strike(e) => Wrapper(&e.body),
        Content::Overline(e) => Wrapper(&e.body),
        Content::SmallCaps { body, .. } => Wrapper(body),
        Content::Hide(e) => Wrapper(&e.body),
        Content::PdfArtifact(e) => Wrapper(&e.body),
        Content::HtmlFrame(e) => Wrapper(&e.body),
        Content::Quote(e) if !e.block => Wrapper(&e.body),
        Content::Text(text) if text.is_empty() => Leaf(Neutral),
        Content::Equation(e) if e.block => Leaf(Break),
        Content::Raw(e) if e.block => Leaf(Break),
        Content::Text(_)
        | Content::Symbol(_)
        | Content::SmartQuote(_)
        | Content::Linebreak(_)
        | Content::HSpace(_)
        | Content::Boxed(_)
        | Content::Ref(_)
        | Content::Cite(_)
        | Content::Footnote(_)
        | Content::CounterDisplay(_)
        | Content::StateDisplay(_)
        | Content::CounterDisplayCallback(_)
        | Content::Equation(_)
        | Content::Raw(_)
        | Content::MathSequence(_)
        | Content::MathIdent(_)
        | Content::MathText(_)
        | Content::MathFrac(_)
        | Content::MathAttach(_)
        | Content::MathPrimes(_)
        | Content::MathRoot(_)
        | Content::MathStretch(_)
        | Content::MathDelimited(_)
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
        | Content::MathStyled(_) => Leaf(Inline),
        Content::Empty
        | Content::Space
        | Content::SpaceFromNewline
        | Content::Metadata(_)
        | Content::State(_)
        | Content::StateUpdate(_)
        | Content::CounterUpdate(_)
        | Content::ContextBlock(_)
        | Content::Dynamic(_)
        | Content::PdfAttach(_)
        | Content::HtmlElem(_)
        | Content::Asset { .. }
        | Content::GridHLine(_)
        | Content::GridVLine(_)
        | Content::TableHLine(_)
        | Content::TableVLine(_) => Leaf(Neutral),
        Content::Parbreak
        | Content::Par { .. }
        | Content::Heading(_)
        | Content::Title(_)
        | Content::ListItem(_)
        | Content::EnumItem(_)
        | Content::TermItem(_)
        | Content::Terms(_)
        | Content::Quote(_)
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
        | Content::Table(_)
        | Content::TableHeader(_)
        | Content::TableFooter(_)
        | Content::TableCell(_)
        | Content::SetPage(_)
        | Content::PageRun(_)
        | Content::Align(_)
        | Content::Place(_)
        | Content::Flush(_)
        | Content::Divider(_)
        | Content::Document { .. }
        | Content::Pad(_)
        | Content::VSpace(_)
        | Content::Pagebreak(_)
        | Content::Colbreak(_)
        | Content::Stack(_)
        | Content::Block(_)
        | Content::Bibliography(_)
        | Content::FootnoteEntry(_)
        | Content::Repeat(_)
        | Content::Columns(_)
        | Content::Outline(_)
        | Content::OutlineEntry(_) => Leaf(Break),
    }
}

fn paragraph_lead(content: &Content) -> ParagraphLead {
    match paragraph_role(content) {
        ParagraphRole::Structure(inner) | ParagraphRole::Wrapper(inner) => {
            paragraph_lead(inner)
        }
        ParagraphRole::Sequence(parts) => parts
            .iter()
            .map(paragraph_lead)
            .find(|lead| *lead != ParagraphLead::Neutral)
            .unwrap_or(ParagraphLead::Neutral),
        ParagraphRole::Leaf(lead) => lead,
    }
}

fn paragraph_breaks(content: &Content) -> bool {
    match paragraph_role(content) {
        ParagraphRole::Structure(inner) | ParagraphRole::Wrapper(inner) => {
            paragraph_breaks(inner)
        }
        ParagraphRole::Sequence(parts) => parts.iter().any(paragraph_breaks),
        ParagraphRole::Leaf(lead) => lead == ParagraphLead::Break,
    }
}

fn paragraph_scope(
    content: &Content,
    walk: &crate::entities::introspector::ParagraphWalk,
) -> Option<bool> {
    let fragment = |body: &Content| Some(!paragraph_breaks(body));
    match content {
        Content::Figure(_) => Some(false),
        Content::Block(e) => fragment(&e.body),
        Content::Boxed(e) => fragment(&e.body),
        Content::Place(e) => fragment(&e.body),
        Content::Pad(e) => fragment(&e.body),
        Content::Columns(e) => fragment(&e.body),
        Content::Repeat(e) => fragment(&e.body),
        Content::Transform(e) => fragment(&e.body),
        Content::Footnote(e) => fragment(&e.body),
        Content::Heading(e) => fragment(&e.body),
        Content::Title(e) => fragment(&e.body),
        Content::GridCell(e) => fragment(&e.body),
        Content::PageRun(e) => fragment(&e.body),
        Content::TableCell(e) => fragment(e.visual()),
        Content::FigureCaption(e) => fragment(&e.body),
        Content::FootnoteEntry(e) => fragment(&e.note),
        Content::Quote(e) if e.block => fragment(&e.body),
        Content::Stack(e) => Some(!e.children.iter().any(paragraph_breaks)),
        Content::ListItem(e) => Some(
            !(e.tight == Some(false) || walk.scope.wide || paragraph_breaks(&e.body)),
        ),
        Content::EnumItem(e) => Some(
            !(e.tight == Some(false) || walk.scope.wide || paragraph_breaks(&e.body)),
        ),
        Content::TermItem(e) => Some(
            !(walk.scope.wide
                || paragraph_breaks(&e.term)
                || paragraph_breaks(&e.description)),
        ),
        Content::Align(_) => Some(walk.scope.inline),
        Content::Table(_)
        | Content::Grid(_)
        | Content::Terms(_)
        | Content::Equation(_)
        | Content::Outline(_)
        | Content::OutlineEntry(_)
        | Content::Bibliography(_) => Some(true),
        Content::Source(_)
        | Content::ShowRecipe(_)
        | Content::Realized(_)
        | Content::Located(_)
        | Content::Empty
        | Content::Text(_)
        | Content::Symbol(_)
        | Content::Space
        | Content::SpaceFromNewline
        | Content::Parbreak
        | Content::Sequence(_)
        | Content::HtmlElem(_)
        | Content::HtmlFrame(_)
        | Content::Par { .. }
        | Content::Strong(_)
        | Content::Emph(_)
        | Content::Raw(_)
        | Content::Link(_)
        | Content::MathSequence(_)
        | Content::MathIdent(_)
        | Content::MathText(_)
        | Content::MathFrac(_)
        | Content::MathAttach(_)
        | Content::MathPrimes(_)
        | Content::MathRoot(_)
        | Content::MathStretch(_)
        | Content::MathDelimited(_)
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
        | Content::Image(_)
        | Content::Shape(_)
        | Content::Curve(_)
        | Content::GridHeader(_)
        | Content::GridFooter(_)
        | Content::SetPage(_)
        | Content::Flush(_)
        | Content::Styled(_)
        | Content::Divider(_)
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
        | Content::Hide(_)
        | Content::HSpace(_)
        | Content::VSpace(_)
        | Content::Pagebreak(_)
        | Content::Colbreak(_)
        | Content::Cite(_)
        | Content::TableHeader(_)
        | Content::TableFooter(_)
        | Content::GridHLine(_)
        | Content::GridVLine(_)
        | Content::TableHLine(_)
        | Content::TableVLine(_)
        | Content::Metadata(_)
        | Content::State(_)
        | Content::StateUpdate(_)
        | Content::StateDisplay(_)
        | Content::CounterDisplayCallback(_)
        | Content::ContextBlock(_)
        | Content::Dynamic(_) => None,
    }
}

fn issue_paragraph(
    intr: &mut TagIntrospector,
    tags: &mut Vec<Tag>,
    content: Content,
) -> Location {
    let location = Location::from_raw(
        PARAGRAPH_OCCURRENCE_BASE | u128::from(intr.paragraph_walk.issued),
    );
    intr.paragraph_walk.issued += 1;
    intr.counters.observe_location(location);
    intr.state.observe_location(location);
    let info = ElementInfo {
        payload: ElementPayload::NativeElement,
        label: None,
    };
    populate_intr_from_tag_start(intr, &info, location);
    intr.elements.insert(
        location,
        crate::entities::value::IntrospectedContent::new(content, None),
    );
    tags.push(Tag::Start(location, Box::new(info)));
    location
}

fn open_paragraph(intr: &mut TagIntrospector, tags: &mut Vec<Tag>, depth: usize) {
    if intr.paragraph_walk.scope.open.is_some() {
        return;
    }
    let location = issue_paragraph(intr, tags, Content::par(Content::Empty));
    intr.paragraph_walk.scope.open = Some(crate::entities::introspector::OpenParagraph {
        location,
        depth,
        body: Vec::new(),
    });
}

fn collect_paragraph_part(intr: &mut TagIntrospector, content: &Content, depth: usize) {
    if let Some(open) = &mut intr.paragraph_walk.scope.open {
        if depth <= open.depth {
            open.depth = depth;
            open.body.push(content.clone());
        }
    }
}

fn close_paragraph(intr: &mut TagIntrospector, tags: &mut Vec<Tag>) {
    let Some(open) = intr.paragraph_walk.scope.open.take() else { return };
    let mut body = open.body;
    while body.last().is_some_and(|part| {
        matches!(
            part.source_body(),
            Content::Space | Content::SpaceFromNewline | Content::Empty
        )
    }) {
        body.pop();
    }
    let paragraph = Content::par(Content::sequence(body));
    tags.push(Tag::End(open.location, hash_content(&paragraph)));
    intr.elements.insert(
        open.location,
        crate::entities::value::IntrospectedContent::new(paragraph, None),
    );
}

fn enter_paragraph_scope(
    intr: &mut TagIntrospector,
    inline: bool,
) -> crate::entities::introspector::ParagraphScope {
    std::mem::replace(
        &mut intr.paragraph_walk.scope,
        crate::entities::introspector::ParagraphScope {
            inline,
            depth: 0,
            open: None,
            wide: false,
        },
    )
}

fn leave_paragraph_scope(
    intr: &mut TagIntrospector,
    tags: &mut Vec<Tag>,
    saved: crate::entities::introspector::ParagraphScope,
) {
    close_paragraph(intr, tags);
    intr.paragraph_walk.scope = saved;
}

#[expect(
    clippy::too_many_arguments,
    reason = "C008: A recursão adiciona forced_location e root traversal à mesma travessia"
)]
pub(super) fn walk_at(
    content: &Content,
    locator: &mut Locator,
    tags: &mut Vec<Tag>,
    intr: &mut TagIntrospector,
    auto_label_counter: &mut usize,
    lang: Option<&crate::entities::lang::Lang>,
    chain: &StyleChain,
    label_from_parent: Option<&Label>,
    forced_location: Option<Location>,
    root_visit: RootVisit,
    math: bool,
) {
    if math
        || matches!(root_visit, RootVisit::OriginalOnly | RootVisit::PlannedRootOnly)
        || intr.original_walk_depth > 0
    {
        walk_node(
            content,
            locator,
            tags,
            intr,
            auto_label_counter,
            lang,
            chain,
            label_from_parent,
            forced_location,
            root_visit,
            math,
        );
        return;
    }
    let outermost = intr.paragraph_walk.walks == 0;
    intr.paragraph_walk.walks += 1;
    let depth = intr.paragraph_walk.scope.depth;
    let structural = matches!(
        paragraph_role(content),
        ParagraphRole::Structure(_) | ParagraphRole::Sequence(_)
    );
    if !structural && !intr.paragraph_walk.scope.inline {
        match paragraph_lead(content) {
            ParagraphLead::Inline => {
                open_paragraph(intr, tags, depth);
                collect_paragraph_part(intr, content, depth);
            }
            ParagraphLead::Break => close_paragraph(intr, tags),
            ParagraphLead::Neutral => collect_paragraph_part(intr, content, depth),
        }
    }
    if let Content::Par { .. } = content {
        close_paragraph(intr, tags);
        let location = issue_paragraph(intr, tags, content.clone());
        let saved = enter_paragraph_scope(intr, true);
        walk_node(
            content,
            locator,
            tags,
            intr,
            auto_label_counter,
            lang,
            chain,
            label_from_parent,
            forced_location,
            root_visit,
            math,
        );
        leave_paragraph_scope(intr, tags, saved);
        tags.push(Tag::End(location, hash_content(content)));
    } else if let Some(inline) = paragraph_scope(content, &intr.paragraph_walk) {
        let saved = enter_paragraph_scope(intr, inline);
        if let Content::Terms(e) = content {
            intr.paragraph_walk.scope.wide =
                matches!(e.lexical("tight"), Some(Value::Bool(false)));
        }
        walk_node(
            content,
            locator,
            tags,
            intr,
            auto_label_counter,
            lang,
            chain,
            label_from_parent,
            forced_location,
            root_visit,
            math,
        );
        leave_paragraph_scope(intr, tags, saved);
    } else {
        intr.paragraph_walk.scope.depth += 1;
        walk_node(
            content,
            locator,
            tags,
            intr,
            auto_label_counter,
            lang,
            chain,
            label_from_parent,
            forced_location,
            root_visit,
            math,
        );
        intr.paragraph_walk.scope.depth -= 1;
    }
    intr.paragraph_walk.walks -= 1;
    if outermost {
        close_paragraph(intr, tags);
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "C008: A recursão adiciona forced_location e root traversal à mesma travessia"
)]
fn walk_node(
    content: &Content,
    locator: &mut Locator,
    tags: &mut Vec<Tag>,
    intr: &mut TagIntrospector,
    auto_label_counter: &mut usize,
    lang: Option<&crate::entities::lang::Lang>,
    // P363 (F-5a, introspect-chain): a chain léxica threaded no walk. Empurrada
    // ao descer num `Content::Styled` (espelho de `layout/mod.rs:1248`), carrega o
    // gate de numbering (`X.numbering`) para o introspect ler de UMA fonte só (a
    // chain) no de-bake (P364). **Aditivo aqui** — usada pelo push em `Styled` e
    // pela probe `#[cfg(test)]` no arm Heading; os reads de gate continuam no campo
    // assado até o P364. Separação gate-vs-número: NÃO toca o contador (P335).
    chain: &StyleChain,
    label_from_parent: Option<&Label>,
    forced_location: Option<Location>,
    root_visit: RootVisit,
    math: bool,
) {
    if math {
        if let Content::Equation(eq) = content.source_body() {
            if root_visit != RootVisit::OriginalOnly {
                walk_at(
                    &eq.body,
                    locator,
                    tags,
                    intr,
                    auto_label_counter,
                    lang,
                    chain,
                    None,
                    None,
                    RootVisit::Full,
                    true,
                );
            }
            return;
        }
    }

    if let Some(child) =
        crate::compiler::realize::reference_supplements::prepared_reference_supplement(
            content,
        )
    {
        walk_at(
            child,
            locator,
            tags,
            intr,
            auto_label_counter,
            lang,
            chain,
            None,
            None,
            RootVisit::Full,
            math,
        );
        return;
    }
    if let Content::ContextBlock(block) = content {
        if crate::compiler::realize::reference_supplements::is_reference_supplement_producer(block) {
            let location = forced_location.unwrap_or_else(|| locator.next());
            locator.observe(location);
            intr.counters.observe_location(location);
            intr.state.observe_location(location);
            intr.context_block_locations.insert(block.id, location);
            return;
        }
    }
    if intr.original_walk_depth > 0 {
        if let Content::Figure(figure) = content.source_body() {
            if figure.resolved_kind.is_none() {
                return;
            }
        }
    }
    match content {
        Content::Located(e) => {
            locator.observe(e.location);
            if let Content::ContextBlock(block) = e.body.source_body() {
                if crate::compiler::realize::reference_supplements::is_reference_supplement_producer(block) {
                    walk_at(&e.body, locator, tags, intr, auto_label_counter, lang, chain, None, Some(e.location), root_visit, math);
                    return;
                }
            }
            if !intr.elements.contains_key(&e.location) {
                walk_at(
                    &e.body,
                    locator,
                    tags,
                    intr,
                    auto_label_counter,
                    lang,
                    chain,
                    label_from_parent,
                    Some(e.location),
                    root_visit,
                    math,
                );
            } else if let Some(child) =
                crate::compiler::realize::reference_supplements::prepared_reference_supplement(
                    e.body.source_body(),
                )
            {
                // A produced reference copy continues its occurrence; only
                // its selected supplement is new content.
                walk_at(
                    child,
                    locator,
                    tags,
                    intr,
                    auto_label_counter,
                    lang,
                    chain,
                    None,
                    None,
                    RootVisit::Full,
                    math,
                );
            } else if let Some(citation) =
                crate::compiler::realize::reference_supplements::converted_citation(
                    e.body.source_body(),
                )
            {
                walk_at(
                    citation,
                    locator,
                    tags,
                    intr,
                    auto_label_counter,
                    lang,
                    chain,
                    None,
                    None,
                    RootVisit::Full,
                    math,
                );
            } else if let Content::Table(t) = &e.body {
                if t.resolved.is_some() && root_visit != RootVisit::OriginalOnly {
                    walk_table_visual(
                        t,
                        locator,
                        tags,
                        intr,
                        auto_label_counter,
                        lang,
                        chain,
                    );
                }
            } else if root_visit != RootVisit::OriginalOnly
                && intr.element_at(e.location).is_some_and(|shown| {
                    std::mem::discriminant(occurrence_root(shown))
                        == std::mem::discriminant(occurrence_root(&e.body))
                })
            {
                walk_at(
                    &e.body,
                    locator,
                    tags,
                    intr,
                    auto_label_counter,
                    lang,
                    chain,
                    label_from_parent,
                    Some(e.location),
                    RootVisit::ChildrenOnly,
                    math,
                );
            }
            return;
        }
        Content::Realized(e) => {
            intr.original_walk_depth += 1;
            let original_start = tags.len();
            walk_at(
                &e.original,
                locator,
                tags,
                intr,
                auto_label_counter,
                lang,
                chain,
                label_from_parent,
                None,
                RootVisit::OriginalOnly,
                math,
            );
            if uncopied_note(e) {
                let host = tags[original_start..].iter().find_map(|tag| {
                    if let Tag::Start(location, _) = tag {
                        Some(*location)
                    } else {
                        None
                    }
                });
                walk_at(
                    &e.original,
                    locator,
                    tags,
                    intr,
                    auto_label_counter,
                    lang,
                    chain,
                    None,
                    host,
                    RootVisit::ChildrenOnly,
                    math,
                );
            }
            intr.original_walk_depth -= 1;
            let shown_end = take_enclosing_end(tags, original_start);
            if root_visit == RootVisit::OriginalOnly {
                tags.extend(shown_end);
                return;
            }
            walk_at(
                &e.visual,
                locator,
                tags,
                intr,
                auto_label_counter,
                lang,
                chain,
                label_from_parent.filter(|_| !is_occurrence(&e.original)),
                None,
                RootVisit::Full,
                math,
            );
            tags.extend(shown_end);
            return;
        }
        Content::Source(e) => {
            walk_at(
                &e.body,
                locator,
                tags,
                intr,
                auto_label_counter,
                lang,
                chain,
                label_from_parent,
                forced_location,
                root_visit,
                math,
            );
            return;
        }
        Content::ShowRecipe(e) => {
            walk_at(
                &e.body,
                locator,
                tags,
                intr,
                auto_label_counter,
                lang,
                chain,
                label_from_parent,
                forced_location,
                root_visit,
                math,
            );
            return;
        }
        Content::Empty
        | Content::Text(_)
        | Content::Space
        | Content::SpaceFromNewline
        | Content::Parbreak
        | Content::Sequence(_)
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
        | Content::Equation(_)
        | Content::MathSequence(_)
        | Content::Symbol(_)
        | Content::MathIdent(_)
        | Content::MathText(_)
        | Content::MathFrac(_)
        | Content::MathAttach(_)
        | Content::MathPrimes(_)
        | Content::MathRoot(_)
        | Content::MathStretch(_)
        | Content::MathDelimited(_)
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
        | Content::Styled(_)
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
        | Content::Dynamic(_) => {}
    }
    // P162 .E + P191B: emissão Tag::Start em paralelo, antes da mutação
    // de estado. populate_intr_from_tag_start popula sub-stores intr no
    // momento da emissão (ADR-0071).
    let emitted_loc = if root_visit == RootVisit::ChildrenOnly {
        None
    } else if math && laid_out_by_math(content) {
        // Locatable elements parity (2026-12-04): the math layouter lays
        // these out in its own Layouter, which takes no step of this stream.
        None
    } else if let (Content::Label(label), true) =
        (content, super::locatable::label_owns_location(content))
    {
        let loc = forced_location.unwrap_or_else(|| locator.next());
        intr.counters.observe_location(loc);
        intr.state.observe_location(loc);
        let info = ElementInfo {
            payload: ElementPayload::NativeElement,
            label: Some(Label(label.name.to_string())),
        };
        populate_intr_from_tag_start(intr, &info, loc);
        intr.elements.insert(
            loc,
            crate::entities::value::IntrospectedContent::new(content.clone(), None),
        );
        tags.push(Tag::Start(loc, Box::new(info)));
        Some(loc)
    } else if let Some(mut payload) = do_extract_payload(content) {
        let loc = forced_location.unwrap_or_else(|| locator.next());
        // F-5a de-bake (P364, §3a.9): a equação **não baka** mais o gate. O
        // payload tira `numbering_active` da **chain** aqui (introspect-chain
        // P363), no momento da emissão — a consumição posterior (`from_tags` /
        // `populate_intr_from_tag_start`) não tem chain. Fonte única. (`block`
        // segue no payload; o gate efetivo é `block && numbering` no consumidor.)
        if let ElementPayload::Equation {
            numbering_active,
            numbering_pattern,
            numbering_callback,
            supplement,
            supplement_lang,
            number_align,
            alt,
            ..
        } = &mut payload
        {
            match chain.custom("equation.numbering") {
                Some(Value::Str(s)) => {
                    *numbering_active = true;
                    *numbering_pattern = Some(s.clone());
                    *numbering_callback = None;
                }
                Some(Value::Func(f)) => {
                    *numbering_active = true;
                    *numbering_pattern = None;
                    *numbering_callback = Some(f.clone());
                }
                _ => {
                    *numbering_active = false;
                    *numbering_pattern = None;
                    *numbering_callback = None;
                }
            }
            *supplement =
                chain.custom("equation.supplement").cloned().unwrap_or(Value::Auto);
            *supplement_lang = chain.lang();
            *number_align = match chain.custom("equation.number-align") {
                Some(Value::Align(align)) => *align,
                _ => crate::entities::layout_types::Align2D {
                    h: Some(crate::entities::layout_types::HAlign::End),
                    v: Some(crate::entities::layout_types::VAlign::Horizon),
                },
            };
            *alt = chain.custom("equation.alt").cloned().unwrap_or(Value::None);
        }
        // P788: bake da flag de numbering do Heading a partir da chain
        // (mesmo padrão dos bakes de Equation/Figure/Table abaixo). A fonte
        // é `custom("heading.numbering") == Bool(true)` (canal `rules.rs`).
        if let ElementPayload::Heading { numbering_active, .. } = &mut payload {
            *numbering_active =
                matches!(chain.custom("heading.numbering"), Some(Value::Bool(true)));
        }
        // F-5a de-bake (P365): a figura não baka mais o padrão. `is_counted` é o
        // placeholder (`caption.is_some()`, de `to_payload`) **ANDado** com o gate
        // do padrão lido da chain aqui. **P1034** — default da linguagem é "1",
        // logo ausente conta; só `Some(Value::None)` desactiva explicitamente.
        if let ElementPayload::Figure { is_counted, caption_text, .. } = &mut payload {
            *is_counted = !matches!(chain.custom("figure.numbering"), Some(Value::None));
            // `outlined: false` keeps the figure out of the list of figures.
            if matches!(chain.custom("figure.outlined"), Some(Value::Bool(false))) {
                *caption_text = None;
            }
        }
        // P461: a table não baka o padrão. `is_counted` placeholder
        // (`caption.is_some()`, de `to_payload`) **ANDado** com o gate
        // `table.numbering` lido da chain. Fonte única.
        if let ElementPayload::Table { is_counted, .. } = &mut payload {
            *is_counted &= matches!(chain.custom("table.numbering"), Some(Value::Str(_)));
        }
        intr.counters.observe_location(loc);
        intr.state.observe_location(loc);
        let info = ElementInfo { payload, label: label_from_parent.cloned() };
        populate_intr_from_tag_start(intr, &info, loc);
        // P844 (achado #47 de P831): regista o Content do elemento para
        // `Introspector::element_at` — `query()` devolve o elemento
        // (paridade vanilla), não só a Location.
        let fields = match content {
            Content::Footnote(note) => {
                let numbering = match &note.numbering {
                    Some(crate::entities::numbering::Numbering::Pattern(pattern)) => {
                        Value::Str(pattern.clone())
                    }
                    Some(crate::entities::numbering::Numbering::Func(func)) => {
                        Value::Func(func.clone())
                    }
                    None => match chain.custom("footnote.numbering") {
                        Some(Value::Str(pattern)) => Value::Str(pattern.clone()),
                        Some(Value::Func(func)) => Value::Func(func.clone()),
                        Some(_) | None => Value::Str("1".into()),
                    },
                };
                let mut fields = indexmap::IndexMap::default();
                let body = match &note.reference {
                    Some(label) => Value::Label(label.clone()),
                    None => Value::Content(note.body.clone()),
                };
                fields.insert("body".into(), body);
                if let Some(label) = label_from_parent {
                    fields.insert("label".into(), Value::Label(label.clone()));
                    let key = crate::entities::counter::CounterKey::Selector(
                        crate::entities::selector::Selector::Kind(
                            crate::entities::element_kind::ElementKind::Footnote,
                        ),
                    );
                    if let (None, Value::Str(pattern), Some(number)) =
                        (&note.reference, &numbering, intr.flat_counter_at(&key, loc))
                    {
                        let marker = crate::entities::counter_format::format_counter(
                            &[number],
                            pattern.as_str(),
                        )
                        .unwrap_or_else(|| number.to_string());
                        intr.resolved_labels.insert(label.clone(), marker);
                    }
                }
                fields.insert("numbering".into(), numbering);
                Some(fields)
            }
            Content::Strong(e) => {
                let mut fields = indexmap::IndexMap::default();
                fields.insert("delta".into(), Value::Int(300));
                fields.insert("body".into(), Value::Content(e.body.clone()));
                if let Some(label) = label_from_parent {
                    fields.insert("label".into(), Value::Label(label.clone()));
                }
                Some(fields)
            }
            Content::Emph(e) => {
                let mut fields = indexmap::IndexMap::default();
                fields.insert("body".into(), Value::Content(e.body.clone()));
                if let Some(label) = label_from_parent {
                    fields.insert("label".into(), Value::Label(label.clone()));
                }
                Some(fields)
            }
            Content::Heading(heading) => {
                Some(heading::snapshot_fields(heading, chain, label_from_parent))
            }
            Content::Raw(raw) => {
                let mut fields: indexmap::IndexMap<_, _, _> =
                    crate::compiler::eval::rules::apply::prepared_raw_fields(raw, chain)
                        .into_iter()
                        .collect();
                if let Some(label) = label_from_parent {
                    fields.insert("label".into(), Value::Label(label.clone()));
                }
                Some(fields)
            }
            Content::Figure(figure) => {
                crate::compiler::realize::figure::synthesized_fields(
                    figure,
                    chain,
                    label_from_parent,
                )
            }
            Content::Source(_)
            | Content::ShowRecipe(_)
            | Content::Realized(_)
            | Content::Located(_)
            | Content::Empty
            | Content::Text(_)
            | Content::Space
            | Content::SpaceFromNewline
            | Content::Parbreak
            | Content::Sequence(_)
            | Content::HtmlElem(_)
            | Content::HtmlFrame(_)
            | Content::Par { .. }
            | Content::Title(_)
            | Content::ListItem(_)
            | Content::EnumItem(_)
            | Content::Link(_)
            | Content::Equation(_)
            | Content::MathSequence(_)
            | Content::Symbol(_)
            | Content::MathIdent(_)
            | Content::MathText(_)
            | Content::MathFrac(_)
            | Content::MathAttach(_)
            | Content::MathPrimes(_)
            | Content::MathRoot(_)
            | Content::MathStretch(_)
            | Content::MathDelimited(_)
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
            | Content::Styled(_)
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
        };
        let mut entry =
            crate::entities::value::IntrospectedContent::new(content.clone(), fields);
        if matches!(content, Content::Heading(_))
            && chain.custom("heading.supplement").is_some()
        {
            entry = entry.with_heading_styles(
                crate::entities::style::Styles::from_delta(chain.collapse()),
            );
        }
        intr.elements.insert(loc, entry);
        tags.push(Tag::Start(loc, Box::new(info)));
        Some(loc)
    } else {
        None
    };

    if root_visit == RootVisit::PlannedRootOnly {
        if let Some(loc) = emitted_loc {
            tags.push(Tag::End(loc, hash_content(content)));
        }
        return;
    }

    if root_visit == RootVisit::OriginalOnly && !carries_root(content) {
        if let Content::Heading(h) = content {
            heading::walk_heading(
                h,
                emitted_loc,
                locator,
                tags,
                intr,
                auto_label_counter,
                lang,
                chain,
                root_visit,
            );
        } else if let (Content::OutlineEntry(_), Some(location)) = (content, emitted_loc)
        {
            intr.kind_index
                .entry(ElementKind::OutlineEntry)
                .or_default()
                .push(location);
        }
        if let Some(loc) = emitted_loc {
            tags.push(Tag::End(loc, hash_content(content)));
        }
        return;
    }
    let child_math = child_math_scope(content, math);
    macro_rules! walk_math_children {
        ($children:expr) => {
            for item in $children {
                walk_at(
                    item,
                    locator,
                    tags,
                    intr,
                    auto_label_counter,
                    lang,
                    chain,
                    None,
                    None,
                    RootVisit::Full,
                    child_math,
                );
            }
        };
    }
    match content {
        Content::Source(_) | Content::Located(_) | Content::Realized(_) | Content::ShowRecipe(_) => unreachable!("carriers dispatched above"),
        Content::Sequence(seq) => {
            let shown = seq.len() == 2 && context_marker(&seq[0]);
            let mut shown_end = None;
            for (index, item) in seq.iter().enumerate() {
                let start = tags.len();
                walk_at(item, locator, tags, intr, auto_label_counter, lang, chain, None, None, RootVisit::Full, child_math);
                if shown && index == 0 {
                    shown_end = take_enclosing_end(tags, start);
                }
            }
            tags.extend(shown_end);
        }
        Content::MathSequence(seq) => {
            for item in seq.iter() {
                walk_at(item, locator, tags, intr, auto_label_counter, lang, chain, None, None, RootVisit::Full, child_math);
            }
        }
        Content::MathFrac(e) => walk_math_children!([&e.num, &e.den]),
        Content::MathAttach(e) => {
            walk_math_children!(std::iter::once(&e.base).chain(present_attachments(e)))
        }
        Content::MathRoot(e) => {
            walk_math_children!(e.index.iter().chain(std::iter::once(&e.radicand)))
        }
        Content::MathStretch(e) => walk_math_children!([&e.body]),
        Content::MathDelimited(e) => walk_math_children!([&e.body]),
        Content::MathLr(e) => walk_math_children!([&e.body]),
        Content::MathMid(e) => walk_math_children!([&e.body]),
        Content::MathCancel(e) => walk_math_children!([&e.body]),
        Content::MathUnderline(e) => walk_math_children!([&e.body]),
        Content::MathOverline(e) => walk_math_children!([&e.body]),
        Content::MathClassOverride(e) => walk_math_children!([&e.body]),
        Content::MathLimitsOverride(e) => walk_math_children!([&e.body]),
        Content::MathStyled(e) => walk_math_children!([&e.body]),
        Content::MathOverbrace(e) => walk_math_children!(std::iter::once(&e.body).chain(&e.annotation)),
        Content::MathUnderbrace(e) => walk_math_children!(std::iter::once(&e.body).chain(&e.annotation)),
        Content::MathUnderbracket(e) => walk_math_children!(std::iter::once(&e.body).chain(&e.annotation)),
        Content::MathUnderparen(e) => walk_math_children!(std::iter::once(&e.body).chain(&e.annotation)),
        Content::MathUndershell(e) => walk_math_children!(std::iter::once(&e.body).chain(&e.annotation)),
        Content::MathOverbracket(e) => walk_math_children!(std::iter::once(&e.body).chain(&e.annotation)),
        Content::MathOverparen(e) => walk_math_children!(std::iter::once(&e.body).chain(&e.annotation)),
        Content::MathOvershell(e) => walk_math_children!(std::iter::once(&e.body).chain(&e.annotation)),
        Content::MathMatrix(e) => walk_math_children!(e.rows.iter().flatten()),
        Content::MathCases(e) => walk_math_children!(e.children.iter()),
        Content::MathVec(e) => walk_math_children!(e.children.iter()),
        Content::MathAccent(e) => walk_math_children!([&e.base]),
        Content::MathUnderover(e) => {
            walk_math_children!(std::iter::once(&e.base).chain([&e.under, &e.over].into_iter().flatten()))
        }
        Content::MathOp(e) => walk_math_children!([&e.text]),

        // P863: parágrafo é transparente ao walk.
        Content::Par { body } => walk_at(body, locator, tags, intr, auto_label_counter, lang, chain, label_from_parent, None, RootVisit::Full, child_math),
        Content::PdfArtifact(e) => walk_at(&e.body, locator, tags, intr, auto_label_counter, lang, chain, label_from_parent, None, RootVisit::Full, child_math),
        Content::PageRun(e) => {
            if let Some(Some(body)) = &e.background {
                walk_at(body, locator, tags, intr, auto_label_counter, lang, chain, None, None, RootVisit::Full, child_math);
            }
            if let Some(crate::entities::page_running::PageMarginal::Content(body)) = &e.header {
                walk_at(body, locator, tags, intr, auto_label_counter, lang, chain, None, None, RootVisit::Full, child_math);
            }
            walk_at(&e.body, locator, tags, intr, auto_label_counter, lang, chain, label_from_parent, None, RootVisit::Full, child_math);
            if let Some(crate::entities::page_running::PageMarginal::Content(body)) = &e.footer {
                walk_at(body, locator, tags, intr, auto_label_counter, lang, chain, None, None, RootVisit::Full, child_math);
            }
            if let Some(Some(body)) = &e.foreground {
                walk_at(body, locator, tags, intr, auto_label_counter, lang, chain, None, None, RootVisit::Full, child_math);
            }
        }
        Content::HtmlFrame(e) => walk_at(&e.body, locator, tags, intr, auto_label_counter, lang, chain, label_from_parent, None, RootVisit::Full, child_math),

        // F-5b fatia 1 (P371): strong/emph são transparentes ao walk (morfologia,
        // sem custom/locatável) — descem no body, como o arm `Styled`.
        Content::Strong(e) => walk_at(&e.body, locator, tags, intr, auto_label_counter, lang, chain, None, None, RootVisit::Full, child_math),
        Content::Emph(e)   => walk_at(&e.body, locator, tags, intr, auto_label_counter, lang, chain, None, None, RootVisit::Full, child_math),

        // P408: smallcaps é transparente ao walk (morfologia, não locatável).
        Content::SmallCaps { body, .. } => walk_at(body, locator, tags, intr, auto_label_counter, lang, chain, None, None, RootVisit::Full, child_math),

        // P856 — ListItem/EnumItem são transparentes ao walk para que labels
        // anexadas ao conteúdo de um item sejam processadas (paridade vanilla
        // `cannot reference text`).
        Content::ListItem(e) => walk_at(&e.body, locator, tags, intr, auto_label_counter, lang, chain, label_from_parent, None, RootVisit::Full, child_math),
        Content::EnumItem(e) => walk_at(&e.body, locator, tags, intr, auto_label_counter, lang, chain, label_from_parent, None, RootVisit::Full, child_math),

        Content::Heading(h) => heading::walk_heading(
            h, emitted_loc, locator, tags, intr, auto_label_counter, lang, chain, root_visit,
        ),

        Content::Title(e) => {
            walk_at(&e.body, locator, tags, intr, auto_label_counter, lang, chain, None, None, RootVisit::Full, child_math);
        }

        Content::Equation(e) => {
            // E1 fechada — Reserva 1 materializada em P199B (cenário α
            // por construção): SetEquationNumbering popula intr.state;
            // populate_intr arm Equation aplica counter gated por
            // `block && intr.state.value_at("numbering_active:equation",
            // loc) == Some(Bool(true))`.
            //
            // P190I (M6 fechado): mutação `state.step_flat("equation")`
            // ELIMINADA — populate_intr arm Equation já aplica counter
            // a `intr.counters["equation"]` no momento da emission. Walk
            // arm Equation puro — apenas desce em body.
            walk_at(&e.body, locator, tags, intr, auto_label_counter, lang, chain, None, None, RootVisit::Full, child_math);
        }

        Content::Figure(e) => {
            let (body, caption) = (&e.body, &e.caption);
            // P197B (cenário α) — caminho Introspector activo desde
            // P184 (variant ElementPayload::Figure + populate_intr arm
            // Figure + sub-store CounterRegistry chave `figure:{kind}`
            // + consumer C3 P184D `figure_number_at_index`).
            //
            // P190H (M6 categoria Figures eliminada): mutações walk
            // arm Figure ELIMINADAS (Opção α `.D`):
            // - `state.local_figure_counters.entry(...) += 1`.
            // - `state.figure_numbers.entry(...).push(...)`.
            // - Helper `compute_figure` removido (orphan após
            //   eliminação dos consumers walk-side).
            //
            // populate_intr Figure arm (P191C) já popula
            // `intr.counters["figure:{kind}"]` no momento da Tag::Start
            // emission (gated por `is_counted`). compute_labelled
            // (P191C migrated) consume via `intr.flat_counter_at`.
            // Layouter consumer C3 consume via `figure_number_at_index`
            // (P184D). Walk arm Figure agora puro — apenas desce em
            // body + caption.
            // Locatable elements parity (2026-12-04): vanilla realizes the
            // caption as its own `figure.caption`, before the body at the top.
            let host = emitted_loc.or(forced_location);
            let caption_top = matches!(
                chain.custom("figure.caption.position"),
                Some(Value::Align(crate::entities::layout_types::Align2D {
                    v: Some(crate::entities::layout_types::VAlign::Top),
                    ..
                }))
            );
            let derived_caption = |cap: &Content| Content::figure_caption(cap.clone(), None, None);
            if let Some(cap) = caption.as_ref().filter(|_| caption_top) {
                record_derived_occurrence(intr, derived_caption(cap), None, host, 0);
            }
            walk_at(body, locator, tags, intr, auto_label_counter, lang, chain, None, None, RootVisit::Full, child_math);
            if let Some(cap) = caption.as_ref().filter(|_| !caption_top) {
                record_derived_occurrence(intr, derived_caption(cap), None, host, 0);
            }
            if let Some(cap) = caption {
                close_paragraph(intr, tags);
                let scope = enter_paragraph_scope(intr, !paragraph_breaks(cap));
                if e.resolved_kind.is_some() && matches!(chain.custom("figure.numbering"), None | Some(Value::Str(_))) {
                    if let Some(Some(supplement)) = &e.resolved_supplement {
                        walk_at(supplement, locator, tags, intr, auto_label_counter, lang, chain, None, None, RootVisit::Full, child_math);
                    }
                }
                walk_at(cap, locator, tags, intr, auto_label_counter, lang, chain, None, None, RootVisit::Full, child_math);
                leave_paragraph_scope(intr, tags, scope);
            }
        }

        // P1473 — figure.caption (escopo reduzido): não-locatável nesta
        // fatia (ver `introspect/locatable.rs`); walk puro em body+separator.
        Content::FigureCaption(e) => {
            walk_at(&e.body, locator, tags, intr, auto_label_counter, lang, chain, None, None, RootVisit::Full, child_math);
            if let Some(sep) = &e.separator {
                walk_at(sep, locator, tags, intr, auto_label_counter, lang, chain, None, None, RootVisit::Full, child_math);
            }
        }

        Content::Label(e) if root_visit == RootVisit::ChildrenOnly => {
            let (forced, visit) = if super::locatable::label_owns_location(content) {
                (None, RootVisit::Full)
            } else {
                (forced_location, RootVisit::ChildrenOnly)
            };
            walk_at(&e.body, locator, tags, intr, auto_label_counter, lang, chain, None, forced, visit, math);
        }
        Content::Label(e) => labelled::walk_label(
            e, locator, tags, intr, auto_label_counter, TraversalEnvironment { lang, chain, math, root_visit },
            emitted_loc,
        ),

        // Lote F-2 S5 (P335): arms populate Set*Numbering removidos com as variantes.

        Content::CounterUpdate(_) => {
            // P198C — E6 fechada estruturalmente (cenário β-promote
            // ADR-0069). Caminho Introspector activo:
            // extract_payload arm emite ElementPayload::CounterUpdate
            // pré-recursão; populate_intr arm CounterUpdate popula
            // CounterRegistry via apply_at (flat) ou
            // apply_hierarchical_at (key="heading").
            //
            // P190I (M6 fechado): mutação legacy
            // `state.step_*`/`state.update_flat` ELIMINADA — `compute_*`
            // helpers migrados para Introspector path location-aware
            // (P191B/C). populate_intr é única fonte da verdade. Walk
            // arm CounterUpdate puro — sem recursão, sem mutação.
        }

        // Passo 101: `Content::Strong`/`Content::Emph` removidos; o caso
        // equivalente de filhos com Labels/contadores dentro de um bloco
        // estilizado está agora coberto pelo arm `Content::Styled` abaixo.

        // Terminais e nós sem efeito em contadores — cobertos explicitamente
        // para que o compilador detecte variantes em falta (sem wildcard silencioso).

        Content::Empty
        | Content::Text(_)
        | Content::Space | Content::SpaceFromNewline
        // P622: Parbreak é leaf estrutural — sem efeito em counters.
        | Content::Parbreak
        | Content::Ref(_)
        | Content::CounterDisplay(_)
        | Content::Raw(_)
        | Content::Link(_)
        | Content::Symbol(_) | Content::MathIdent(_)
        | Content::MathText(_)
        | Content::MathPrimes(_)
        | Content::Flush(_)
        | Content::MathAlignPoint(_)
        | Content::Linebreak(_)
        // P287 — SmartQuote leaf (não-locatable; sem counters).
        | Content::SmartQuote(_)
        | Content::Image(_)
        | Content::SetPage(_)
        | Content::Divider(_)
        // Passo 156D — h/v spacing leaves; sem effect em counters.
        | Content::HSpace(_)
        | Content::VSpace(_)
        // Passo 156E — pagebreak leaf; sem effect em counters.
        | Content::Pagebreak(_)
        // Passo 220 — colbreak leaf; sem effect em counters.
        | Content::Colbreak(_)
        | Content::Shape { .. }
        // P169 (M9): Metadata é terminal — sem efeito em counters.
        // Tag::Start/End já é emitido no topo de walk via extract_payload
        // (que produz `Some(ElementPayload::Metadata)`).
        | Content::Metadata(_)
        // P171 (M9): State e StateUpdate são terminais. Tag emitido
        // no topo via extract_payload.
        | Content::State(_)
        | Content::StateUpdate(_)
        // P240 (M9d/M7+1): StateDisplay terminal. Tag emitido no topo
        // via extract_payload; valor pre-rendered em apply_state_displays.
        | Content::StateDisplay(_)
        // P241 (M9d/M7+2): CounterDisplayCallback terminal paralelo
        // StateDisplay; tag emitido no topo via extract_payload; valor
        // pre-rendered em apply_counter_displays.
        | Content::CounterDisplayCallback(_) => {}

        // Lote F-1 (P334): a fronteira dinâmica é **leaf** no walk — o tag de
        // início (se locatável) já foi emitido acima via `extract_payload`; a
        // travessia dos filhos do nó dinâmico chega com a realização em F-2
        // (L0 `f_fronteira_e1.md` §3a.7). Em F-1 só existe em fixtures.
        Content::Dynamic(_) => {}

        // Passo 154B — Terms / TermItem: descem em items para que filhos
        // com contadores ou labels sejam processados.
        Content::Terms(e) => {
            // Locatable elements parity (2026-12-04): vanilla shows each term
            // of a term list as `strong(term)`, one occurrence per item.
            let host = emitted_loc.or(forced_location);
            for (index, item) in e.items.iter().enumerate() {
                if e.kind == crate::entities::elements::terms::ListKind::Terms {
                    if let Some(term) = term_item(item) {
                        let mut fields = indexmap::IndexMap::default();
                        fields.insert("delta".into(), Value::Int(300));
                        fields.insert("body".into(), Value::Content(term.term.clone()));
                        record_derived_occurrence(intr, Content::strong(term.term.clone()), Some(fields), host, 2 + index);
                    }
                }
                walk_at(item, locator, tags, intr, auto_label_counter, lang, chain, None, None, RootVisit::Full, child_math);
            }
        }
        Content::TermItem(e) => {
            walk_at(&e.term, locator, tags, intr, auto_label_counter, lang, chain, None, None, RootVisit::Full, child_math);
            walk_at(&e.description, locator, tags, intr, auto_label_counter, lang, chain, None, None, RootVisit::Full, child_math);
        }

        // Passo 155 — Quote: walk em body + attribution.
        Content::Quote(e) => {
            walk_at(&e.body, locator, tags, intr, auto_label_counter, lang, chain, None, None, RootVisit::Full, child_math);
            if let Some(a) = &e.attribution {
                let scope = e.block.then(|| {
                    close_paragraph(intr, tags);
                    enter_paragraph_scope(intr, !paragraph_breaks(a))
                });
                walk_at(a, locator, tags, intr, auto_label_counter, lang, chain, None, None, RootVisit::Full, child_math);
                if let Some(scope) = scope {
                    leave_paragraph_scope(intr, tags, scope);
                }
            }
        }

        // Modelo D (Lote 4 P319): decorações — walk no body (não-locatable).
        Content::Underline(e) => walk_at(&e.body, locator, tags, intr, auto_label_counter, lang, chain, None, None, RootVisit::Full, child_math),
        Content::Strike(e)    => walk_at(&e.body, locator, tags, intr, auto_label_counter, lang, chain, None, None, RootVisit::Full, child_math),
        Content::Overline(e)  => walk_at(&e.body, locator, tags, intr, auto_label_counter, lang, chain, None, None, RootVisit::Full, child_math),

        Content::Transform(e) => walk_at(&e.body, locator, tags, intr, auto_label_counter, lang, chain, None, None, RootVisit::Full, child_math),

        Content::Grid(e) => {
            // P224 — Grid refino: walk em header (se houver) + cells + footer.
            if let Some(h) = &e.header { walk_at(h, locator, tags, intr, auto_label_counter, lang, chain, None, None, RootVisit::Full, child_math); }
            for cell in &e.cells { walk_at(cell, locator, tags, intr, auto_label_counter, lang, chain, None, None, RootVisit::Full, child_math); }
            if let Some(f) = &e.footer { walk_at(f, locator, tags, intr, auto_label_counter, lang, chain, None, None, RootVisit::Full, child_math); }
        }

        // P224.B — GridHeader / GridFooter (recurse no body; paridade P157C).
        Content::GridHeader(e) => walk_at(&e.body, locator, tags, intr, auto_label_counter, lang, chain, None, None, RootVisit::Full, child_math),
        Content::GridFooter(e) => walk_at(&e.body, locator, tags, intr, auto_label_counter, lang, chain, None, None, RootVisit::Full, child_math),

        // P224.C — GridCell (recurse no body; paridade P157B TableCell).
        Content::GridCell(e) => walk_at(&e.body, locator, tags, intr, auto_label_counter, lang, chain, None, None, RootVisit::Full, child_math),

        // Passo 512 — linhas em grid/table não têm body recursivo.
        Content::GridHLine(_) | Content::GridVLine(_) => {}
        Content::TableHLine(_) | Content::TableVLine(_) => {}

        // P461 — Table locatable. Tag emitido no walk top; aqui recursa
        // em caption (se houver) + children, espelhando Figure.
        Content::Table(e) => walk_table_visual(e,locator,tags,intr,auto_label_counter,lang,chain),

        // Passo 157B — TableCell (recurse no body).
        Content::TableCell(e) => walk_at(e.visual(), locator, tags, intr, auto_label_counter, lang, chain, None, None, RootVisit::Full, child_math),

        // Passo 157C — par simétrico TableHeader/TableFooter
        // (recurse no body).
        Content::TableHeader(e) => walk_at(&e.body, locator, tags, intr, auto_label_counter, lang, chain, None, None, RootVisit::Full, child_math),
        Content::TableFooter(e) => walk_at(&e.body, locator, tags, intr, auto_label_counter, lang, chain, None, None, RootVisit::Full, child_math),

        // P181H: walk arm puro (P163 invariante restaurada para bib).
        // Pré-P181H (P159C/F): walk mutava `state.bib_entries.extend(...)`
        // e `state.bib_numbers.entry(key).or_insert(...)` directamente.
        // Pós-P181H: tag emitida no topo via `extract_payload` (P181D);
        // BibStore populado por `from_tags` arm Bibliography (P181E).
        // Apenas descida no `title` permanece — `entries` são dados
        // opacos consumidos pelo `extract_payload` que constrói
        // `ElementPayload::Bibliography { entries }`. Cite walk em
        // supplement; sem validação cross-reference (ADR-0017
        // Introspection runtime adiada).
        Content::Bibliography(e) => {
            if let Some(t) = &e.title {
                walk_at(t, locator, tags, intr, auto_label_counter, lang, chain, None, None, RootVisit::Full, child_math);
            }
        }
        Content::Cite(e) => {
            if let Some(s) = &e.supplement { walk_at(s, locator, tags, intr, auto_label_counter, lang, chain, None, None, RootVisit::Full, child_math); }
        }

        // P295 — Footnote walk em body (locatable infrastructure não
        // aplicada em Fase 1; body recurse preserva counters/labels
        // dentro para passes futuros).
        Content::Footnote(_) if root_visit == RootVisit::ChildrenOnly
            && forced_location
                .and_then(|host| derived_location(host, 1))
                .is_some_and(|entry| intr.elements.contains_key(&entry)) => {}
        Content::Footnote(e) => {
            walk_at(&e.body, locator, tags, intr, auto_label_counter, lang, chain, None, None, RootVisit::Full, child_math);
            // Locatable elements parity (2026-12-04): vanilla lays out one
            // `footnote.entry` per note, holding the note itself.
            let note = Content::Footnote(Arc::clone(e));
            record_derived_occurrence(
                intr,
                Content::footnote_entry(note, None, None, None, None),
                None,
                emitted_loc.or(forced_location),
                1,
            );
        }

        // P1473 — footnote.entry (escopo reduzido): não-locatável nesta
        // fatia (ver `introspect/locatable.rs`); walk puro em note+separator.
        Content::FootnoteEntry(e) => {
            walk_at(&e.note, locator, tags, intr, auto_label_counter, lang, chain, None, None, RootVisit::Full, child_math);
            if let Some(sep) = &e.separator {
                walk_at(sep, locator, tags, intr, auto_label_counter, lang, chain, None, None, RootVisit::Full, child_math);
            }
        }

        Content::Align(e) => walk_at(&e.body, locator, tags, intr, auto_label_counter, lang, chain, None, None, RootVisit::Full, child_math),

        Content::Place(e) => walk_at(&e.body, locator, tags, intr, auto_label_counter, lang, chain, None, None, RootVisit::Full, child_math),

        // Passo 156C (ADR-0061 Fase 1) — pad / hide são containers
        // estruturais; descer no body para que counters/labels dentro sejam
        // processados. `Hide` mesmo "ocultando visualmente" mantém a
        // semântica de presence (label/ref dentro de hide ainda resolvem).
        Content::Pad(e) => walk_at(&e.body, locator, tags, intr, auto_label_counter, lang, chain, None, None, RootVisit::Full, child_math),
        Content::Hide(e)           => walk_at(&e.body, locator, tags, intr, auto_label_counter, lang, chain, None, None, RootVisit::Full, child_math),

        // Passo 156G (ADR-0061 Fase 2) — block container; descer no body.
        Content::Block(e) => walk_at(&e.body, locator, tags, intr, auto_label_counter, lang, chain, None, None, RootVisit::Full, child_math),

        // Passo 156H (ADR-0061 Fase 2 sub-passo 2) — box inline container.
        Content::Boxed(e) => walk_at(&e.body, locator, tags, intr, auto_label_counter, lang, chain, None, None, RootVisit::Full, child_math),

        // Passo 156I (ADR-0061 Fase 2 sub-passo 3) — stack compositivo.
        // Walk em cada child em ordem (counters/labels resolvem).
        Content::Stack(e) => {
            for c in e.children.iter() {
                walk_at(c, locator, tags, intr, auto_label_counter, lang, chain, None, None, RootVisit::Full, child_math);
            }
        },

        // Passo 156J (ADR-0061 Fase 3 sub-passo 1) — repeat container.
        // Walk no body uma vez (counters/labels dentro de body
        // resolvem; semântica de repetição é runtime-only e não
        // multiplica state — vanilla repeat também só conta uma vez).
        Content::Repeat(e) => walk_at(&e.body, locator, tags, intr, auto_label_counter, lang, chain, None, None, RootVisit::Full, child_math),
        // P217 (DEBT-56 sub-fase b) — Columns container.
        // Walk no body (counters/labels dentro contam normalmente);
        // sem Tag::Start/End próprio (columns não é locatable).
        // Consumer multi-region em P219.
        Content::Columns(e) => walk_at(&e.body, locator, tags, intr, auto_label_counter, lang, chain, None, None, RootVisit::Full, child_math),

        // Passo 99 (ADR-0038): `Styled` é transparente — desce no body.
        // P363 (introspect-chain): empurra os styles na chain ao descer (espelho de
        // `layout/mod.rs:1248` `push_styles`), para que um heading/equation/figure
        // dentro do `Content::Styled` que o `#set …(numbering:)` embrulha tenha o
        // gate `X.numbering` na chain. Escopado à subárvore (o `pushed` só vale na
        // recursão do `body`).
        Content::Styled(styled) => {
            let body = &styled.body;
            let styles = &styled.styles;
            for (key, value) in &styles.delta().custom {
                if key.as_str() != "outline.prefix-info" {
                    continue;
                }
                let Value::Array(parts) = value else { continue };
                let [Value::Int(parent_key), Value::Int(level), Value::Length(inset)] =
                    parts.as_slice()
                else {
                    continue;
                };
                if let Ok(level) = usize::try_from(*level) {
                    intr.record_outline_prefix_width(
                        *parent_key,
                        level,
                        inset.resolve_pt(0.0),
                    );
                }
            }
            let pushed = chain.push_styles(styles);
            // A highlight origin is its own occurrence: its body neither
            // reuses the forced location nor inherits its label.
            let (label, forced, visit) = if styles.delta().highlight.is_some() {
                (None, None, RootVisit::Full)
            } else {
                (label_from_parent, forced_location, root_visit)
            };
            walk_at(body, locator, tags, intr, auto_label_counter, lang, &pushed, label, forced, visit, math);
        }

        Content::Outline(outline) => {
            // P1406: o corpo realizado é privado e só aparece no candidato
            // pós-introspecção. Descer nele permite recolher `prefix-info`;
            // a store consultável final continua vindo do documento original.
            if let Some(body) = outline.realized_body() {
                walk_at(body, locator, tags, intr, auto_label_counter, lang, chain, label_from_parent, None, RootVisit::Full, child_math);
            }
            // P189B (M5): walk puro para Outline.
            // Mutação `state.has_outline = true` removida; flag obtida
            // via `intr.kind_index.contains_key(&ElementKind::Outline)`
            // (populado por `from_tags` arm Outline P178). Consumer
            // migrado em `mod.rs:1470` (`layout_with_introspector`).
            // `Content::Outline` continua a ser locatable e emite
            // Tag::Start no topo da `walk` fn — apenas a mutação
            // directa em state foi removida.
            //
            // P480 — registo sintético de heading de título em kind_index
            // para paridade de query de count com vanilla (vanilla conta
            // o heading de título do outline via pós-layout; aqui registo
            // pré-layout como entry sintética). headings_for_toc NÃO
            // actualizado — evita TOC auto-referente. Counter NÃO
            // aplicado — título do outline não é secção numerada.
            // Abordagem directa ao kind_index adoptada em vez da Sequence
            // em native_outline (spec P480 §A.1) porque a Sequence faria
            // walk normal do Heading → headings_for_toc receberia o
            // título → layout_outline listaria o próprio título como
            // entrada na TOC (auto-referência). ADR-0108 §6: intenção
            // = count parity; comportamento = registo sintético.
            if !outline.title_was_set() || outline.title.is_some() {
                let title_loc = locator.next();
                intr.kind_index
                    .entry(ElementKind::Heading)
                    .or_default()
                    .push(title_loc);
            }
            intr.outline_elements.push((**outline).clone());
        }

        Content::OutlineEntry(_) => {
            if let Some(location) = emitted_loc {
                intr.kind_index.entry(ElementKind::OutlineEntry).or_default().push(location);
            }
        }

        // P506 — ContextBlock é terminal no walk (a tag já foi emitida no
        // topo via extract_payload; o corpo é uma closure avaliada na
        // fase de expansão pós-introspecção).
        Content::ContextBlock(_) => {}

        // P397 — Document/Asset são metadata/resources; não entram no walk
        // de conteúdo renderizável.
        Content::Document { .. } => {}
        Content::Asset { .. }    => {}

        // Passo 513 — Curve é leaf não-locatable; sem descendência.
        Content::Curve(_) | Content::PdfAttach(_) | Content::HtmlElem(_) => {}
    }

    // P162 .E: emissão Tag::End após recursão. Usa o mesmo Location
    // que o Tag::Start emitido no topo, e o hash determinístico do
    // conteúdo via hash_content.
    if let Some(loc) = emitted_loc {
        tags.push(Tag::End(loc, hash_content(content)));
    }
}

/// Emit only one already-addressed source root into a fresh planned candidate.
/// The local Locator never assigns a semantic identity: each productive root
/// must supply the shared arena's existing location before this entry is called.
pub(super) fn planned_root(
    content: &Content,
    location: Option<Location>,
    chain: &StyleChain,
    label: Option<&Label>,
    intr: &mut TagIntrospector,
    tags: &mut Vec<Tag>,
) {
    let mut locator = Locator::new();
    if let Some(location) = location {
        locator.observe(location);
    }
    let mut auto_label = 0;
    let lang = chain.lang();
    walk_at(
        content,
        &mut locator,
        tags,
        intr,
        &mut auto_label,
        lang.as_ref(),
        chain,
        label,
        location,
        RootVisit::PlannedRootOnly,
        false,
    );
}

fn walk_table_visual(
    e: &crate::entities::elements::table::TableElem,
    locator: &mut Locator,
    tags: &mut Vec<Tag>,
    intr: &mut TagIntrospector,
    auto_label_counter: &mut usize,
    lang: Option<&crate::entities::lang::Lang>,
    chain: &StyleChain,
) {
    if let Some(cap) = &e.caption {
        walk(cap, locator, tags, intr, auto_label_counter, lang, chain, None);
    }
    if let Some(plan) = &e.resolved {
        let mut cells = plan.cells.iter().collect::<Vec<_>>();
        cells.sort_by_key(|c| match c {
            Content::TableCell(c) => c
                .resolved
                .as_ref()
                .map(|r| (r.y + r.rowspan - 1, r.x))
                .unwrap_or((0, 0)),
            _ => (0, 0),
        });
        for c in cells {
            walk(c, locator, tags, intr, auto_label_counter, lang, chain, None);
        }
    } else if let Some(items) = &e.items {
        for c in items {
            walk(c, locator, tags, intr, auto_label_counter, lang, chain, None);
        }
    } else {
        for c in &e.children {
            walk(c, locator, tags, intr, auto_label_counter, lang, chain, None);
        }
    }
}

#[cfg(test)]
mod reserve_tests {
    use super::*;
    use crate::entities::content::{LocatedContent, RealizedContent};
    use crate::entities::style::Styles;
    use std::sync::Arc;

    #[test]
    fn borrowed_reservation_matches_previous_visit_for_nested_table() {
        let located = |id, body| {
            Content::Located(Arc::new(LocatedContent {
                location: Location::from_raw(id),
                body,
            }))
        };
        let cell = Content::table_cell(
            located(17, Content::text("cell")),
            None,
            None,
            None,
            None,
        );
        let table = Content::table(
            vec![],
            vec![],
            vec![cell, located(31, Content::text("tail"))],
        );
        let realized = Content::Realized(Arc::new(RealizedContent {
            original: located(83, Content::text("origin")),
            visual: Content::styled(table, Styles::new()),
        }));
        let tree = Content::sequence(vec![located(5, Content::text("head")), realized]);

        fn old_reserve(content: &Content, locator: &mut Locator) {
            let _ = content.map_content(&mut |node| {
                match node {
                    Content::Located(e) => locator.observe(e.location),
                    Content::Source(e) => old_reserve(&e.body, locator),
                    Content::Realized(e) => old_reserve(&e.original, locator),
                    Content::ShowRecipe(_)
                    | Content::Empty
                    | Content::Text(_)
                    | Content::Space
                    | Content::SpaceFromNewline
                    | Content::Parbreak
                    | Content::Sequence(_)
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
                    | Content::Equation(_)
                    | Content::MathSequence(_)
                    | Content::Symbol(_)
                    | Content::MathIdent(_)
                    | Content::MathText(_)
                    | Content::MathFrac(_)
                    | Content::MathAttach(_)
                    | Content::MathPrimes(_)
                    | Content::MathRoot(_)
                    | Content::MathStretch(_)
                    | Content::MathDelimited(_)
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
                    | Content::Styled(_)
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
                    | Content::Dynamic(_) => {}
                }
                Ok(None)
            });
        }
        let mut old = Locator::new();
        old_reserve(&tree, &mut old);
        let mut borrowed = Locator::new();
        reserve_locations(&tree, &mut borrowed);
        assert_eq!(borrowed.next(), old.next());
        assert_eq!(borrowed.next(), Location::from_raw(85));
    }
}

#[cfg(test)]
mod v16_walk_tests {
    use super::*;
    use crate::entities::{
        content::LocatedContent, file_id::FileId, func::Func, span::Span,
    };

    fn entry_selector() -> Selector {
        Selector::NativeElement(Func::native(
            "outline.entry",
            crate::compiler::stdlib::native_outline_entry,
        ))
    }

    fn source_entry() -> Content {
        Content::outline_entry(1, Content::heading(1, Content::text("reference")), None)
            .with_source_span(Span::from_range(
                FileId::from_raw(std::num::NonZeroU16::new(1).unwrap()),
                2..5,
            ))
    }

    #[test]
    fn v16_walk_entry_emits_own_labeled_tags_without_indexing_element_field() {
        let mut locator = Locator::new();
        let mut tags = Vec::new();
        let mut intr = TagIntrospector::empty();
        let mut auto = 0;
        let label = Label("entry".into());
        walk(
            &source_entry(),
            &mut locator,
            &mut tags,
            &mut intr,
            &mut auto,
            None,
            &StyleChain::default_chain(),
            Some(&label),
        );
        assert_eq!(tags.len(), 2);
        let Tag::Start(location, info) = &tags[0] else { panic!("missing Start") };
        assert_eq!(info.payload, ElementPayload::NativeElement);
        assert_eq!(info.label.as_ref(), Some(&label));
        assert!(matches!(&tags[1], Tag::End(end, _) if end == location));
        assert_eq!(intr.query(&entry_selector()), vec![*location]);
        assert_eq!(
            intr.query(&Selector::Kind(ElementKind::OutlineEntry)),
            vec![*location]
        );
        assert_eq!(intr.query(&Selector::Label(label)), vec![*location]);
        assert!(!intr.kind_index.contains_key(&ElementKind::Heading));
        assert_eq!(auto, 0);
    }

    #[test]
    fn v16_walk_entry_direct_and_synthesized_are_distinct_without_heading_ghosts() {
        let tree = Content::sequence(vec![
            Content::outline(),
            Content::heading(1, Content::text("real")),
            source_entry(),
        ]);
        let intr = crate::compiler::introspect::introspect_with_introspector(&tree);
        let entries = intr.query(&entry_selector());
        assert_eq!(entries.len(), 2);
        assert_eq!(intr.query(&Selector::Kind(ElementKind::OutlineEntry)).len(), 2);
        assert_ne!(entries[0], entries[1]);
        let heading = Selector::NativeElement(Func::native(
            "heading",
            crate::compiler::stdlib::native_heading,
        ));
        assert_eq!(intr.query(&heading).len(), 1);
        let bodies: Vec<_> = entries
            .iter()
            .map(|location| {
                let Content::OutlineEntry(entry) =
                    intr.elements[location].content().source_body()
                else {
                    panic!("entry lost")
                };
                entry.body().unwrap().plain_text()
            })
            .collect();
        assert!(bodies.contains(&"reference".to_string()));
        assert!(bodies.contains(&"real".to_string()));
    }

    #[test]
    fn v16_walk_entry_located_alias_is_indexed_once() {
        let location = Locator::new().next();
        let entry =
            Content::Located(Arc::new(LocatedContent { location, body: source_entry() }));
        let intr = crate::compiler::introspect::introspect_with_introspector(
            &Content::sequence(vec![entry.clone(), entry]),
        );
        assert_eq!(intr.query(&entry_selector()), vec![location]);
        assert_eq!(intr.elements.len(), 1);
    }
}

#[cfg(test)]
mod v16_walk_source_context_tests {
    use super::*;
    use crate::entities::{file_id::FileId, span::Span};

    #[test]
    fn v16_walk_source_table_preserves_forced_location_and_shallow_mode() {
        let table = Content::table(
            vec![],
            vec![],
            vec![Content::heading(1, Content::text("hidden"))],
        )
        .with_source_span(Span::from_range(
            FileId::from_raw(std::num::NonZeroU16::new(1).unwrap()),
            2..5,
        ));
        let forced = Locator::new().next();
        let mut locator = Locator::new();
        let _ = locator.next();
        let _ = locator.next();
        let mut tags = Vec::new();
        let mut intr = TagIntrospector::empty();
        let mut auto = 0;
        walk_at(
            &table,
            &mut locator,
            &mut tags,
            &mut intr,
            &mut auto,
            None,
            &StyleChain::default_chain(),
            None,
            Some(forced),
            RootVisit::OriginalOnly,
            false,
        );
        assert_eq!(tags.len(), 2);
        assert!(matches!(&tags[0], Tag::Start(location, _) if *location == forced));
        assert!(matches!(&tags[1], Tag::End(location, _) if *location == forced));
        assert!(!intr.kind_index.contains_key(&ElementKind::Heading));
        assert_eq!(auto, 0);
    }
}

#[cfg(test)]
mod v16_eval_math_table_root_tests {
    use super::*;
    use crate::entities::{
        content::{LocatedContent, RealizedContent, ShowRecipeContent, SourceContent},
        file_id::FileId,
        span::Span,
    };

    fn source(body: Content) -> Content {
        Content::Source(Arc::new(SourceContent {
            body,
            span: Span::from_range(
                FileId::from_raw(std::num::NonZeroU16::new(1).unwrap()),
                2..5,
            ),
        }))
    }
    fn realized(original: Content, visual: Content) -> Content {
        Content::Realized(Arc::new(RealizedContent { original, visual }))
    }
    fn table() -> Content {
        Content::table(vec![], vec![], vec![Content::heading(1, Content::text("hidden"))])
    }
    fn recipe(body: Content) -> Content {
        Content::ShowRecipe(Arc::new(ShowRecipeContent {
            body,
            textual: false,
            context_id_floor: 0,
            rules: Arc::from([]),
            styles: StyleChain::default_chain(),
            guards: vec![],
            file: FileId::from_raw(std::num::NonZeroU16::new(1).unwrap()),
        }))
    }
    fn observed(content: &Content) -> (Vec<String>, usize) {
        let intr = crate::compiler::introspect::introspect(content);
        let headings = intr
            .query(&Selector::Kind(ElementKind::Heading))
            .into_iter()
            .map(|loc| intr.elements[&loc].content().plain_text())
            .collect();
        (headings, intr.query(&Selector::Kind(ElementKind::Table)).len())
    }
    #[test]
    fn v16_eval_math_raw_table_origin_remains_shallow() {
        assert_eq!(
            observed(&realized(table(), Content::text("replacement"))),
            (vec![], 1)
        );
    }
    #[test]
    fn v16_eval_math_source_table_carriers_hide_original_heading() {
        let loc = Location::from_raw(13);
        let located =
            |body| Content::Located(Arc::new(LocatedContent { location: loc, body }));
        let wrapped_recipe = recipe(source(table()));
        let cases = [
            ("one", source(table())),
            ("nested", source(source(table()))),
            ("located-source", located(source(table()))),
            ("source-located", source(located(table()))),
            ("recipe-source", wrapped_recipe),
            ("recipe-plain", recipe(table())),
        ];
        let actual: Vec<_> = cases
            .into_iter()
            .map(|(name, original)| {
                (name, observed(&realized(original, Content::text("replacement"))))
            })
            .collect();
        let expected: Vec<_> = [
            "one",
            "nested",
            "located-source",
            "source-located",
            "recipe-source",
            "recipe-plain",
        ]
        .into_iter()
        .map(|name| (name, (Vec::<String>::new(), 1)))
        .collect();
        assert_eq!(actual, expected);
    }
    #[test]
    fn v16_eval_math_source_table_keeps_visual_heading_and_location() {
        let loc = Location::from_raw(13);
        let original = Content::Located(Arc::new(LocatedContent {
            location: loc,
            body: source(table()),
        }));
        let doc = realized(original, Content::heading(1, Content::text("shown")));
        assert_eq!(observed(&doc), (vec!["shown".to_string()], 1));
        let intr = crate::compiler::introspect::introspect(&doc);
        assert_eq!(intr.query(&Selector::Kind(ElementKind::Table)), vec![loc]);
    }
    #[test]
    fn v16_eval_math_non_table_source_retains_origin_and_visual() {
        let doc = realized(
            source(Content::heading(1, Content::text("original"))),
            Content::heading(1, Content::text("shown")),
        );
        assert_eq!(
            observed(&doc),
            (vec!["original".to_string(), "shown".to_string()], 0)
        );
    }
    #[test]
    fn v16_eval_math_show_recipe_preserves_location_and_shallow_context() {
        let loc = Location::from_raw(13);
        let original = Content::Located(Arc::new(LocatedContent {
            location: loc,
            body: recipe(source(table())),
        }));
        let doc = realized(original, Content::heading(1, Content::text("shown")));
        let intr = crate::compiler::introspect::introspect(&doc);
        assert_eq!(
            (observed(&doc), intr.query(&Selector::Kind(ElementKind::Table))),
            ((vec!["shown".to_string()], 1), vec![loc])
        );
    }
}

#[cfg(test)]
mod readiness_equation_membership_tests {
    use crate::entities::{
        content::{Content, LocatedContent, RealizedContent},
        counter::CounterKey,
        element_kind::ElementKind,
        introspector::Introspector,
        label::Label,
        layout_types::Length,
        locator::Locator,
        selector::Selector,
        sides::Sides,
        style::Styles,
        value::Value,
    };
    use std::sync::Arc;
    fn index(body: &Content) -> crate::entities::introspector::TagIntrospector {
        crate::compiler::introspect::introspect(body)
    }
    fn inner() -> Content {
        Content::equation(Content::MathIdent("x".into()), false)
    }
    fn metadata() -> Content {
        Content::metadata(Value::Str("M".into()))
    }
    #[test]
    fn readiness_equation_membership_legacy_nested_root_and_raw_body() {
        let intr = index(&Content::equation(inner(), true));
        let roots = intr.query_by_kind(ElementKind::Equation);
        assert_eq!(roots.len(), 1);
        let Content::Equation(outer) = intr.elements[&roots[0]].content().source_body()
        else {
            panic!("outer snapshot")
        };
        assert!(
            matches!(outer.body.source_body(), Content::Equation(_)),
            "raw nested body retained"
        );
    }
    #[test]
    fn readiness_equation_membership_legacy_numbered_nested_steps_once() {
        let origin = Content::styled(
            Content::equation(Content::equation(Content::text("x"), true), true),
            Styles::new().push_custom("equation.numbering", Value::Str("(1)".into())),
        );
        let intr = index(&origin);
        let key = CounterKey::Selector(Selector::Kind(ElementKind::Equation));
        assert_eq!(intr.counter_final_values(&key), Some([1].as_slice()));
    }
    #[test]
    fn readiness_equation_membership_legacy_inline_and_flow_boundaries() {
        let inline = index(&Content::equation(Content::strong(inner()), true));
        assert_eq!(inline.query_by_kind(ElementKind::Equation).len(), 1);
        let flow =
            Content::block(inner(), None, None, Sides::uniform(Length::pt(0.0)), true);
        assert_eq!(
            index(&Content::equation(flow, true))
                .query_by_kind(ElementKind::Equation)
                .len(),
            2
        );
    }
    #[test]
    fn readiness_equation_membership_legacy_inner_label_is_absent() {
        let label = Label("inner".into());
        let intr = index(&Content::equation(Content::label_auto("inner", inner()), true));
        assert!(intr.labels.lookup(&label).is_none());
        assert!(!intr.unreferencable_labels.contains_key(&label));
        let flow = Content::label_auto("outer", Content::equation(inner(), true));
        assert!(index(&flow).labels.lookup(&Label("outer".into())).is_some());
    }
    #[test]
    fn readiness_equation_membership_legacy_original_snapshot_has_no_hidden_children() {
        let mut locator = Locator::new();
        let root = locator.next();
        let original = Content::Located(Arc::new(LocatedContent {
            location: root,
            body: Content::equation(metadata(), true),
        }));
        let hidden = Content::Realized(Arc::new(RealizedContent {
            original: original.clone(),
            visual: Content::Empty,
        }));
        let intr = index(&hidden);
        assert_eq!(intr.query_by_kind(ElementKind::Equation).len(), 1);
        assert!(intr.query_by_kind(ElementKind::Metadata).is_empty());
        let Content::Equation(snapshot) = intr.elements[&root].content().source_body()
        else {
            panic!("snapshot")
        };
        assert!(matches!(snapshot.body, Content::Metadata(_)));
        let actual = locator.next();
        let visual = Content::Located(Arc::new(LocatedContent {
            location: root,
            body: Content::equation(
                Content::Located(Arc::new(LocatedContent {
                    location: actual,
                    body: metadata(),
                })),
                true,
            ),
        }));
        let shown = Content::Realized(Arc::new(RealizedContent { original, visual }));
        assert_eq!(index(&shown).query_by_kind(ElementKind::Metadata), vec![actual]);
    }
}

#[cfg(test)]
mod footnote_columns_tests {
    use crate::entities::{
        content::Content, introspector::Introspector, style_chain::StyleChain,
        value::Value,
    };

    #[test]
    fn footnote_columns_original_occurrence_keeps_numbering_snapshot() {
        let chain = StyleChain::default_chain()
            .push_custom("footnote.numbering", Value::Str("a".into()));
        let body = Content::styled(
            Content::label_auto("n".to_owned(), Content::footnote(Content::text("NOTE"))),
            crate::entities::style::Styles::from_delta(chain.collapse()),
        );
        let intr = crate::compiler::introspect::introspect(&body);
        let loc = intr
            .query_by_label(&crate::entities::label::Label("n".to_owned()))
            .unwrap();
        let fields = intr.elements.get(&loc).and_then(|v| v.fields());
        assert_eq!(
            fields.and_then(|v| v.get("numbering")),
            Some(&Value::Str("a".into()))
        );
        assert_eq!(
            intr.resolved_label_for(&crate::entities::label::Label("n".to_owned())),
            Some("a")
        );
    }
}

#[cfg(test)]
mod figure_counter_introspection_parity_tests {
    use crate::entities::{
        content::Content,
        counter::CounterKey,
        counter_update::CounterUpdate,
        element_kind::ElementKind,
        elements::figure::{FigureElem, FigureKind},
        introspector::Introspector,
        style::Styles,
        value::Value,
    };
    use std::sync::Arc;

    #[test]
    fn counter_updates_inside_math_sequences_are_walked() {
        let update =
            Content::counter_update("t".to_string(), CounterUpdate::Set(vec![3]));
        let body = Content::MathSequence(Arc::from(vec![
            update,
            Content::MathIdent("b".into()),
        ]));
        let intr =
            crate::compiler::introspect::introspect(&Content::equation(body, false));
        assert_eq!(
            intr.counter_final_values(&CounterKey::Str("t".into())),
            Some([3].as_slice())
        );
    }

    #[test]
    fn queried_figures_and_raws_carry_their_synthesized_fields() {
        let figure = Content::Figure(Arc::new(FigureElem {
            placement: None,
            resolved_placement: None,
            body: Content::text("F"),
            caption: Some(Content::text("C")),
            kind: None,
            resolved_kind: Some(FigureKind::Name("x".into())),
            supplement: None,
            resolved_supplement: Some(Some(Content::text("X"))),
        }));
        let figure = Content::styled(
            figure,
            Styles::new().push_custom("figure.numbering", Value::Str("a".into())),
        );
        let raw = Content::styled(
            Content::raw("r", None, false),
            Styles::new().push_custom("raw.lang", Value::Str("rust".into())),
        );
        let intr = crate::compiler::introspect::introspect(&Content::sequence(vec![
            Content::label("f", figure),
            raw,
        ]));
        let figures = intr.query_by_kind(ElementKind::Figure);
        let fields = intr.elements[&figures[0]].fields().expect("figure snapshot");
        assert_eq!(fields.get("numbering"), Some(&Value::Str("a".into())));
        assert_eq!(fields.get("supplement"), Some(&Value::Content(Content::text("X"))));
        assert!(matches!(fields.get("counter"), Some(Value::Counter(_))));
        assert!(matches!(fields.get("label"), Some(Value::Label(_))));
        let Some(Value::Content(caption)) = fields.get("caption") else {
            panic!("synthesized caption")
        };
        assert_eq!(caption.get_field("numbering"), Some(Value::Str("a".into())));
        let raw = intr
            .elements
            .values()
            .find(|entry| matches!(entry.content().source_body(), Content::Raw(_)))
            .expect("queried raw");
        let fields = raw.fields().expect("raw snapshot");
        assert_eq!(fields.get("lang"), Some(&Value::Str("rust".into())));
    }
}

#[cfg(test)]
mod shown_output_tests {
    use super::*;
    use crate::entities::{
        content::RealizedContent, elements::context_block::ContextBlockElem, func::Func,
        selector::Selector,
    };
    use std::sync::Arc;

    #[test]
    fn a_shown_element_encloses_its_output() {
        let realized = Content::Realized(Arc::new(RealizedContent {
            original: Content::heading(1, Content::text("H")),
            visual: Content::metadata(Value::None),
        }));
        let intr = introspect_with_introspector(&realized);
        let within = Selector::Within {
            base: Box::new(Selector::Kind(ElementKind::Metadata)),
            ancestor: Box::new(Selector::Kind(ElementKind::Heading)),
        };
        assert_eq!(intr.query(&within).len(), 1);
    }

    #[test]
    fn a_context_encloses_its_resolved_output() {
        let context = Content::ContextBlock(Arc::new(ContextBlockElem {
            id: 7,
            closure: Func::native("unused", |_, _, _, _| Ok(Value::None)),
        }));
        let resolved =
            Content::Sequence(vec![context, Content::metadata(Value::None)].into());
        let intr = introspect_with_introspector(&resolved);
        let shown = intr.query(&Selector::Kind(ElementKind::Metadata));
        assert_eq!(shown.len(), 1);
        let parent = intr.parent_locations.get(&shown[0]).copied().unwrap();
        assert!(intr.element_at(parent).is_some_and(|element| matches!(
            element.source_body(),
            Content::ContextBlock(_)
        )));
    }
}

#[cfg(test)]
mod shown_product_tests {
    use super::*;
    use crate::entities::content::{LocatedContent, RealizedContent};
    use std::sync::Arc;

    fn realized(original: Content, visual: Content) -> Content {
        Content::Realized(Arc::new(RealizedContent { original, visual }))
    }

    fn located(id: u128, body: Content) -> Content {
        Content::Located(Arc::new(LocatedContent {
            location: Location::from_raw(id),
            body,
        }))
    }

    fn marker() -> Content {
        Content::metadata(Value::None)
    }

    fn count(content: &Content, kind: ElementKind) -> usize {
        introspect_with_introspector(content)
            .query(&Selector::Kind(kind))
            .len()
    }

    fn derived(content: &Content) -> usize {
        introspect_with_introspector(content)
            .elements
            .values()
            .filter(|entry| matches!(entry.content(), Content::FootnoteEntry(_)))
            .count()
    }

    #[test]
    fn a_replaced_element_hides_its_children() {
        for original in [
            Content::quote(marker(), None, true, true),
            Content::strong(marker()),
            Content::smallcaps(marker()),
            Content::heading(1, marker()),
            Content::Par { body: Box::new(marker()) },
            Content::label("l", Content::strong(marker())),
            Content::sequence(vec![marker(), Content::text("x")]),
            realized(Content::strong(marker()), marker()),
        ] {
            let shown = realized(original.clone(), Content::Empty);
            assert_eq!(count(&shown, ElementKind::Metadata), 0, "{original:?}");
        }
        let shown = realized(Content::heading(1, marker()), Content::Empty);
        assert_eq!(count(&shown, ElementKind::Heading), 1);
    }

    #[test]
    fn each_copy_of_the_shown_element_visits_its_children() {
        let copy = |child| located(3, Content::strong(located(child, marker())));
        let raw = located(3, Content::strong(marker()));
        for copies in 0..3 {
            let visual = Content::sequence((0..copies).map(|n| copy(10 + n)).collect());
            let intr = introspect_with_introspector(&realized(raw.clone(), visual));
            let strongs = intr
                .elements
                .values()
                .filter(|entry| matches!(entry.content(), Content::Strong(_)))
                .count();
            assert_eq!(strongs, 1);
            assert_eq!(
                intr.query(&Selector::Kind(ElementKind::Metadata)).len(),
                copies as usize
            );
        }
    }

    #[test]
    fn a_shown_heading_keeps_one_outline_entry() {
        let heading = || located(3, Content::heading(1, marker()));
        let intr = introspect_with_introspector(&realized(heading(), heading()));
        assert_eq!(intr.query(&Selector::Kind(ElementKind::Heading)).len(), 1);
        assert_eq!(intr.outlined_heading_locations.len(), 1);
        assert_eq!(intr.query(&Selector::Kind(ElementKind::Metadata)).len(), 1);
    }

    #[test]
    fn the_label_stays_on_the_shown_element() {
        let shown = Content::label_auto(
            "b",
            realized(
                located(3, Content::heading(1, Content::text("B"))),
                located(4, Content::strong(located(3, Content::text("B")))),
            ),
        );
        let intr = introspect_with_introspector(&shown);
        let label = Selector::Label(Label("b".into()));
        assert_eq!(intr.query(&label), vec![Location::from_raw(3)]);
    }

    #[test]
    fn a_shown_note_lays_out_one_entry() {
        let raw = || located(3, Content::footnote(marker()));
        let copy = || located(3, Content::footnote(located(9, marker())));
        for visual in [
            Content::Empty,
            Content::text("x"),
            copy(),
            Content::sequence(vec![copy(), copy()]),
        ] {
            let shown = realized(raw(), visual);
            assert_eq!(derived(&shown), 1);
            assert_eq!(count(&shown, ElementKind::Metadata), 1);
        }
        assert_eq!(count(&realized(raw(), marker()), ElementKind::Metadata), 2);
    }
}

#[cfg(test)]
mod paragraph_occurrence_tests {
    use super::*;
    use crate::entities::{elements::block::BlockElem, selector::Selector};
    use std::sync::Arc;

    fn paragraphs(intr: &TagIntrospector) -> Vec<Location> {
        let mut found: Vec<Location> = intr
            .elements
            .iter()
            .filter(|(_, entry)| matches!(entry.content(), Content::Par { .. }))
            .map(|(location, _)| *location)
            .collect();
        found.sort_by_key(|location| intr.counters.order_key(*location));
        found
    }

    fn strongs(intr: &TagIntrospector) -> Vec<Location> {
        let mut found: Vec<Location> = intr
            .elements
            .iter()
            .filter(|(_, entry)| matches!(entry.content(), Content::Strong(_)))
            .map(|(location, _)| *location)
            .collect();
        found.sort_by_key(|location| intr.counters.order_key(*location));
        found
    }

    fn block(body: Content) -> Content {
        Content::Block(Arc::new(BlockElem::plain(body)))
    }

    #[test]
    fn flow_text_forms_located_paragraphs() {
        let content = Content::sequence(vec![
            Content::strong(Content::text("s")),
            Content::Space,
            Content::text("a"),
            Content::Parbreak,
            Content::heading(1, Content::strong(Content::text("h"))),
            Content::Parbreak,
            Content::text("b"),
        ]);
        let intr = introspect_with_introspector(&content);
        let pars = paragraphs(&intr);
        assert_eq!(pars.len(), 2);
        assert!(pars.iter().all(|location| is_derived_occurrence(*location)));
        let strongs = strongs(&intr);
        assert_eq!(strongs.len(), 2);
        assert_eq!(intr.parent_locations.get(&strongs[0]), Some(&pars[0]));
        assert_ne!(intr.parent_locations.get(&strongs[1]), Some(&pars[0]));
        assert_ne!(intr.parent_locations.get(&strongs[1]), Some(&pars[1]));
        let heading = intr.query_by_kind(ElementKind::Heading)[0];
        assert!(!intr.parent_locations.contains_key(&heading));
        let within = Selector::Within {
            base: Box::new(Selector::Location(strongs[0])),
            ancestor: Box::new(Selector::Location(pars[0])),
        };
        assert_eq!(intr.query(&within), vec![strongs[0]]);
    }

    #[test]
    fn fragments_form_paragraphs_only_with_breaks() {
        let lone = introspect_with_introspector(&block(Content::text("x")));
        assert!(paragraphs(&lone).is_empty());
        let broken = introspect_with_introspector(&block(Content::sequence(vec![
            Content::text("x"),
            Content::Parbreak,
            Content::text("y"),
        ])));
        assert_eq!(paragraphs(&broken).len(), 2);
        let heading =
            introspect_with_introspector(&Content::heading(1, Content::text("h")));
        assert!(paragraphs(&heading).is_empty());
    }

    #[test]
    fn wide_list_items_hold_paragraphs() {
        let list = |tight: bool| {
            let mut named = indexmap::IndexMap::default();
            named.insert("tight".into(), Value::Bool(tight));
            Content::list_like(
                crate::entities::elements::terms::ListKind::List,
                vec![
                    Content::list_item(Content::text("a")),
                    Content::list_item(Content::text("b")),
                ],
                Some(Arc::new(named)),
            )
        };
        assert!(paragraphs(&introspect_with_introspector(&list(true))).is_empty());
        assert_eq!(paragraphs(&introspect_with_introspector(&list(false))).len(), 2);
    }
}

//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/introspect/locatable.md
//! @prompt-hash e02e9752
//! @layer L1
//! @updated 2026-10-16
//!
//! `is_locatable` — função pura `&Content → bool`. P164 (M2 Introspection).
//!
//! Match exaustivo (sem `_ => false`): compilador força revisão quando
//! variant novo é adicionado a `Content`. No domínio de produtores ordinários,
//! `is_locatable(c) == extract_payload(c).is_some()`, incluindo OutlineEntry.
//! A síntese pós-walk permanece separada; Dynamic delega ao elemento.

use crate::entities::content::Content;

/// Classifica se `content` é uma variante locatable (queryable pela
/// introspecção). M1 cobre 3 kinds: `Heading`, `Figure`, `Cite`.
///
/// No domínio ordinário, equivale a `extract_payload(c).is_some()` sem
/// construir payload ou calcular hash. OutlineEntry tem delegação nativa;
/// Dynamic depende do contrato de kind/payload do elemento.
pub fn is_locatable(content: &Content) -> bool {
    match content {
        Content::Source(e) => is_locatable(&e.body),
        Content::Located(e) => is_locatable(&e.body),
        Content::Realized(_) | Content::ShowRecipe(_) => false,
        Content::Strong(_) | Content::Emph(_) => true,
        // ── Locatable elements parity (2026-12-04) — native elements the
        // pinned vanilla declares `Locatable` (`location.rs:26-52`).
        // `Terms` carries the grouped list/enum/terms set (realize/lists.rs).
        // A page reference stays outside this package (see the owner).
        Content::Ref(e) => e.form == crate::entities::elements::r#ref::RefForm::Normal,
        Content::Title(_)
        | Content::Raw(_)
        | Content::Link(_)
        | Content::Image(_)
        | Content::PdfAttach(_)
        | Content::Divider(_)
        | Content::Terms(_)
        | Content::Quote(_)
        | Content::Underline(_)
        | Content::Strike(_)
        | Content::Overline(_) => true,
        // Highlight has no own variant: its occurrence is the Styled origin
        // that `show highlight` already matches (selector_matching.rs).
        Content::Styled(e) => e.styles.delta().highlight.is_some(),
        // ── Locatable em M1 ──────────────────────────────────────────
        Content::Heading(_) => true,
        Content::Figure(_) => true,
        Content::Cite    { .. } => true,

        // ── Locatable em M9 (P169) — Metadata é queriable ──────────
        Content::Metadata(_) => true,

        // ── Locatable em M9 (P171) — State e StateUpdate ───────────
        Content::State(_) => true,
        Content::StateUpdate(_) => true,

        // ── Locatable em P240 (M9d/M7+1) — StateDisplay. Walk emite
        // tag para que `apply_state_displays` pre-renderize Content
        // resultado callback pós-fixpoint; layout arm consome via
        // `state_display_value`.
        Content::StateDisplay(_) => true,

        // ── Locatable em P241 (M9d/M7+2) — CounterDisplayCallback
        // paralelo StateDisplay. Walk emite tag; `apply_counter_displays`
        // pré-renderiza Content via `apply_func(callback,
        // [Value::Array(counter_state)], ctx, engine)` pós-fixpoint;
        // layout arm consome via `counter_display_value`.
        // Distinto de `Content::CounterDisplay { kind }` legacy
        // (não-locatable; single-pass Layouter directo).
        Content::CounterDisplayCallback(_) => true,

        // ── Locatable em P506 — ContextBlock (delayed evaluation via
        // `context { expr }`). Walk emite tag para capturar a Location
        // onde o bloco aparece; expansão pós-introspecção avalia o closure.
        Content::ContextBlock(block) => !crate::compiler::realize::reference_supplements::is_reference_supplement_producer(block),

        // ── Locatable em P178 — Outline fecha lacuna #7 ────────────
        Content::Outline(_) => true,
        Content::OutlineEntry(_) => true,

        // ── Locatable em P181D — Bibliography (decisão P181A
        // cláusula 4 = Opção β walk puro). `from_tags` arm popula
        // `BibStore` (P181E pendente). Suporta plano P181 para
        // fechar lacuna #6.
        Content::Bibliography(_) => true,

        // ── Locatable em P182C — SetHeadingNumbering emite
        // `StateUpdate { key: "numbering_active:heading", ... }` via
        // `extract_payload`. `from_tags` arm `StateUpdate` (P171/P173)
        // popula `StateRegistry`. Suporta plano P182 para fechar
        // lacuna #4. Walk arm canonical em `introspect.rs:455–457`
        // continua write paralelo legacy (M6 elimina).

        // ── Locatable em P199B — SetEquationNumbering emite
        // `StateUpdate { key: "numbering_active:equation", ... }` via
        // `extract_payload`. Reusa arm `from_tags::StateUpdate`
        // (P171/P173) genérica. Materializa Reserva 1 (E1 P189B).
        // Cenário α por construção (ADR-0069) — caminho Introspector
        // activa imediatamente porque toda infraestrutura downstream
        // já estava pronta (Layouter equation.rs:32-33
        // substitution-with-fallback adormecida). Walk arm canonical
        // continua write paralelo legacy (M6 elimina).

        // ── Locatable em P186D — Equation. Combinado com arm em
        // `extract_payload` (P186C) repõe invariante
        // `is_locatable ↔ extract_payload.is_some()`. `from_tags`
        // arm Equation (P186E) gate `block && state numbering_active:equation`
        // — counter dormente em produção até `Content::SetEquationNumbering`
        // (passo dedicado, fora da série P186). Suporta C2
        // desbloqueio per ADR-0068 (eixo 2 P183C); consumer migra
        // em P188.
        Content::Equation(_) => true,

        // ── Locatable em P198C — CounterUpdate (cenário β-promote
        // ADR-0069). `extract_payload` emite
        // `ElementPayload::CounterUpdate { key, action }` pré-recursão;
        // `from_tags` arm aplica a `CounterRegistry` via `apply_at`
        // (flat) ou `apply_hierarchical_at` (key="heading"). Walk
        // arm legacy (E6 P189B) preservado como write paralelo M5
        // porque `compute_*` helpers leem `state.flat`/`hierarchical`
        // durante walk; cleanup orgânico em M6.
        Content::CounterUpdate(_) => true,

        // ── Locatable em P461 — Table. Counter flat `"table"` populado
        // quando caption + `table.numbering` presentes na chain;
        // `extract_payload` emite `ElementPayload::Table`. Desbloqueia
        // label/ref para tables em Trilha 2.
        Content::Table(_) => true,

        // ── Locatable em P1016 — Footnote. Counter flat `"footnote"`
        // avança uma vez por nota (sem gate, ao contrário de Table);
        // `extract_payload` emite `ElementPayload::Footnote`. Substitui
        // `Layouter::footnote_counter`, e desbloqueia `counter(footnote)`
        // (paridade vanilla, ver `compiler/introspect.md` §P1016). Revoga
        // o scope-out de P295 Fase 1.
        Content::Footnote(_) => true,

        // ── Lote F-1 (P334): a fronteira dinâmica é locatável SE o
        // elemento de utilizador declarar um `element_kind`. Mantém o
        // invariante `is_locatable ↔ extract_payload.is_some()` (o arm de
        // `extract_payload` despacha `e.to_payload()`).
        Content::Dynamic(e) => e.dyn_element_kind().is_some(),

        // ── Não-locatable ──────────────────────────────────────────
        Content::Empty
        | Content::Text(_)
        | Content::Space | Content::SpaceFromNewline
        // P622: Parbreak não é locatable — é cola estrutural.
        | Content::Parbreak
        | Content::PageRun(_)
        // P863: Par é contentor de parágrafo; não é locatable.
        | Content::Par { .. }
        | Content::Sequence(_)
        | Content::ListItem(_)
        | Content::EnumItem(_)
        | Content::MathSequence(_)
        | Content::Symbol(_) | Content::MathIdent(_)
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
        | Content::Label(_)
        | Content::CounterDisplay(_)
        | Content::Shape { .. }
        | Content::Curve(_)
        | Content::Transform(_)
        | Content::Grid(_)
        | Content::SetPage(_)
        | Content::Align(_)
        | Content::Place(_)
        | Content::Flush(_)
        | Content::TermItem(_)
        // P408 — SmallCaps é não-locatable (stub transparente; cosmtico inline).
        | Content::SmallCaps { .. }
        // P287 — SmartQuote leaf não-locatable (glyph único; sem identidade
        // queryable; paridade Space/Linebreak).
        | Content::SmartQuote(_)
        | Content::Pad(_)
        | Content::Hide(_)
        | Content::HSpace(_)
        | Content::VSpace(_)
        | Content::Pagebreak(_)
        // P220: Colbreak não-locatable (event leaf; paridade Pagebreak).
        | Content::Colbreak(_)
        | Content::Stack(_)
        | Content::Boxed(_)
        | Content::Block(_)
        | Content::TableCell(_)
        | Content::TableHeader { .. }
        | Content::TableFooter { .. }
        // P224 — Grid refino + variants novos não-locatable (paridade
        // Table*; events estructurais sem identidade observable).
        | Content::GridHeader { .. }
        | Content::GridFooter { .. }
        | Content::GridCell(_)
        // Passo 512 — linhas em grid/table não-locatable.
        | Content::GridHLine(_)
        | Content::GridVLine(_)
        | Content::TableHLine(_)
        | Content::TableVLine(_)
        | Content::Repeat(_)
        // P217 — Columns container não-locatable (transparente para
        // introspect; consumer multi-region em P219).
        | Content::Columns(_)
        // P296 — Math accent/cancel não-locatable (paralelo
        // MathFrac/MathRoot/MathDelimited; math structural inerte).
        | Content::MathAccent(_)
        | Content::MathCancel(_)
        | Content::MathUnderline(_)
        | Content::MathOverline(_)
        | Content::MathVec(_)
        // P772y — Math class override não-locatable (paralelo P296/P298).
        | Content::MathClassOverride(_)
        // P992 — Math limits override não-locatable (limits()/scripts()).
        | Content::MathLimitsOverride(_)
        // P297 — Math underover não-locatable (paralelo P296).
        | Content::MathUnderover(_)
        // P298 — Math op não-locatable.
        | Content::MathOp(_)
        // P311b.2 — MathStyled não-locatable (math structural; wrap glyph).
        | Content::MathStyled(_)
        // P397 — Document/Asset pertencem ao alvo bundle; fora desta paridade paged.
        | Content::Document { .. }
        | Content::Asset { .. }
        | Content::PdfArtifact(_)
        | Content::HtmlElem(_)
        | Content::HtmlFrame(_)
        // P1473 — `figure.caption`/`footnote.entry`, escopo reduzido:
        // construção sem síntese/realização, não participam da
        // introspecção nesta fatia (nenhuma delas emite payload).
        | Content::FigureCaption(_)
        | Content::FootnoteEntry(_) => false,
    }
}

/// A label whose target is no occurrence of its own carries the labelled
/// element's location (vanilla `typst-realize/src/lib.rs:546-556`).
pub fn label_owns_location(content: &Content) -> bool {
    if let Content::Label(label) = content.source_body() {
        !target_has_occurrence(&label.body)
    } else {
        false
    }
}

/// Whether the walk's label propagation reaches an occurrence of the target
/// itself, or the target is no element at all.
fn target_has_occurrence(content: &Content) -> bool {
    let content = content.source_body();
    if let Content::ShowRecipe(e) = content {
        target_has_occurrence(&e.body)
    } else if let Content::Styled(e) = content {
        is_locatable(content) || target_has_occurrence(&e.body)
    } else if let Content::Par { body } = content {
        target_has_occurrence(body)
    } else if let Content::PdfArtifact(e) = content {
        target_has_occurrence(&e.body)
    } else if let Content::PageRun(e) = content {
        target_has_occurrence(&e.body)
    } else if let Content::HtmlFrame(e) = content {
        target_has_occurrence(&e.body)
    } else if let Content::ListItem(e) = content {
        target_has_occurrence(&e.body)
    } else if let Content::EnumItem(e) = content {
        target_has_occurrence(&e.body)
    } else {
        matches!(
            content,
            Content::Located(_)
                | Content::Realized(_)
                | Content::Label(_)
                | Content::Ref(_)
                | Content::Empty
                | Content::Space
                | Content::SpaceFromNewline
                | Content::Parbreak
        ) || is_locatable(content)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_on_nonlocatable_targets_own_a_location() {
        let styled = |body| Content::styled(body, crate::entities::style::Styles::new());
        for body in [
            Content::text("t"),
            Content::linebreak(),
            Content::sequence(vec![Content::text("a"), Content::text("b")]),
            styled(Content::text("s")),
        ] {
            assert!(
                label_owns_location(&Content::label_auto("x", body.clone())),
                "{body:?}"
            );
            assert!(label_owns_location(&Content::label("x", body)));
        }
        for body in [
            Content::heading(1, Content::Empty),
            styled(Content::heading(1, Content::Empty)),
            Content::strong(Content::text("s")),
            Content::equation(Content::Empty, true),
            Content::reference("y"),
            Content::Empty,
            Content::Space,
            Content::Parbreak,
        ] {
            assert!(
                !label_owns_location(&Content::label_auto("x", body.clone())),
                "{body:?}"
            );
        }
        assert!(!label_owns_location(&Content::text("t")));
        assert!(!is_locatable(&Content::label_auto("x", Content::text("t"))));
    }

    #[test]
    fn p1339_own_emphasis_occurrences_are_locatable() {
        for content in [Content::strong(Content::Empty), Content::emph(Content::Empty)] {
            assert!(is_locatable(&content));
            assert!(crate::compiler::introspect::extract_payload::extract_payload(
                &content
            )
            .is_some());
        }
        assert!(!is_locatable(&Content::text("plain")));
    }
    use crate::compiler::introspect::extract_payload::extract_payload;
    use ecow::EcoString;

    // ── Cobertura locatable ──────────────────────────────────────────

    #[test]
    fn heading_e_locatable() {
        let c = Content::heading(1, Content::Empty);
        assert!(is_locatable(&c));
    }

    #[test]
    fn figure_e_locatable() {
        let c = Content::figure(Content::Empty, None, None, None);
        assert!(is_locatable(&c));
    }

    #[test]
    fn cite_e_locatable() {
        let c = Content::cite("k".to_string(), None, None);
        assert!(is_locatable(&c));
    }

    // ── Cobertura não-locatable ─────────────────────────────────────

    #[test]
    fn text_nao_e_locatable() {
        let c = Content::Text(EcoString::from("plain"));
        assert!(!is_locatable(&c));
    }

    #[test]
    fn empty_nao_e_locatable() {
        assert!(!is_locatable(&Content::Empty));
    }

    #[test]
    fn space_nao_e_locatable() {
        for space in [Content::Space, Content::SpaceFromNewline] {
            assert!(!is_locatable(&space));
            assert!(extract_payload(&space).is_none());
        }
    }

    #[test]
    fn sequence_nao_e_locatable() {
        let c = Content::Sequence(std::sync::Arc::from(vec![Content::Empty]));
        assert!(!is_locatable(&c));
    }

    #[test]
    fn labelled_nao_e_locatable_mesmo_que_target_seja() {
        // Labelled em si não é locatable — o target é (via wrapping
        // mechanism em walk). Esta é uma propriedade da função pura
        // is_locatable: olha apenas para o nó actual, não para
        // children.
        let c = Content::label_auto("x".to_string(), Content::heading(1, Content::Empty));
        assert!(!is_locatable(&c));
    }

    // ── Invariante: is_locatable(c) == extract_payload(c).is_some() ──

    fn build_minimal_for_each_variant() -> Vec<Content> {
        // Constrói representante de cada bucket relevante. Não cobre
        // todas as 56 variants — uma instância por bucket é suficiente
        // para verificar a invariante (a invariante é estrutural sobre
        // o match em ambas as funções).
        vec![
            // Locatable (4)
            Content::heading(1, Content::Empty),
            Content::figure(Content::Empty, None, None, None),
            Content::cite("k", None, None),
            // P461: Table passa a locatable.
            Content::table(Vec::new(), Vec::new(), Vec::new()),
            // Não-locatable: amostra representativa
            Content::Empty,
            Content::Text(EcoString::from("t")),
            Content::Space,
            Content::Sequence(std::sync::Arc::from(vec![Content::Empty])),
            Content::label_auto("x".to_string(), Content::Empty),
            Content::reference("y"),
            Content::outline(),
            Content::linebreak(),
            Content::divider(),
            Content::math_align_point(),
            Content::list_item(Content::Empty),
            // Passo 513 — Curve não-locatable.
            Content::curve_move(
                crate::entities::layout_types::Length::pt(0.0),
                crate::entities::layout_types::Length::pt(0.0),
            ),
            // P186D: Equation cobertura no test de invariante.
            // Lacuna pré-existente — Equation estava omitida do
            // helper, escondendo divergências entre is_locatable e
            // extract_payload se houvesse erro de sincronização.
            Content::equation(Content::Empty, true),
        ]
    }

    #[test]
    fn invariante_is_locatable_equivale_extract_payload_is_some() {
        for c in build_minimal_for_each_variant() {
            assert_eq!(
                is_locatable(&c),
                extract_payload(&c).is_some(),
                "invariante violada para variant {c:?}"
            );
        }
    }

    // ── P169 (M9 sub-passo 1) — Metadata locatable ───────────────────────

    #[test]
    fn metadata_e_locatable() {
        let c = Content::metadata(crate::entities::value::Value::Int(42));
        assert!(is_locatable(&c));
        // Invariante: extract_payload deve produzir Some.
        assert!(extract_payload(&c).is_some());
    }

    // ── P181D — Bibliography locatable ───────────────────────────────────

    #[test]
    fn bibliography_e_locatable() {
        let c = Content::bibliography(vec![], None);
        assert!(is_locatable(&c));
        // Invariante: extract_payload deve produzir Some.
        assert!(extract_payload(&c).is_some());
    }

    // Lote F-2 S5 (P335): `set_heading_numbering_e_locatable` removido — a
    // variante saiu (numeração via chain léxica; já não é locatável/marcador).
}

/// Locatable elements parity (2026-12-04): language-level query evidence
/// measured against the pinned vanilla (`location.rs:26-52`).
#[cfg(test)]
mod locatable_elements_parity_tests {
    use super::is_locatable;
    use crate::compiler::eval::eval_for_test;
    use crate::compiler::introspect::extract_payload::extract_payload;
    use crate::compiler::stdlib as std_;
    use crate::contracts::world::World;
    use crate::entities::content::Content;
    use crate::entities::element_payload::ElementPayload;
    use crate::entities::file_id::FileId;
    use crate::entities::font_book::FontBook;
    use crate::entities::func::Func;
    use crate::entities::introspector::{Introspector, TagIntrospector};
    use crate::entities::location::Location;
    use crate::entities::selector::Selector;
    use crate::entities::source::Source;
    use crate::entities::value::Value;
    use crate::entities::world_types::{
        Bytes, Datetime, FileError, FileResult, Font, Library,
    };
    use std::num::NonZeroU16;

    type Native = fn(
        &mut crate::compiler::eval::EvalContext,
        &crate::entities::args::Args,
        &dyn World,
        FileId,
    ) -> crate::entities::source_result::SourceResult<Value>;

    struct Doc {
        library: Library,
        book: FontBook,
        source: Source,
    }

    impl World for Doc {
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
        fn today(
            &self,
            _: Option<crate::entities::duration::Duration>,
        ) -> Option<Datetime> {
            None
        }
    }

    /// The introspection of an evaluated document, as `query` reads it.
    fn introspect(text: &str) -> TagIntrospector {
        let id = FileId::from_raw(NonZeroU16::new(1).unwrap());
        let doc = Doc {
            library: Library::new(),
            book: FontBook::new(),
            source: Source::new(id, text.to_string()).expect("valid Source test fixture"),
        };
        let module = eval_for_test(&doc, &doc.source).expect("valid document fixture");
        let content = module
            .introspection_content()
            .or_else(|| module.content())
            .expect("content");
        crate::compiler::introspect::introspect_with_introspector(content)
    }

    fn select(name: &'static str, call: Native) -> Selector {
        Selector::NativeElement(Func::native(name, call))
    }

    fn found(intr: &TagIntrospector, name: &'static str, call: Native) -> Vec<Location> {
        intr.query(&select(name, call))
    }

    fn field(intr: &TagIntrospector, location: Location, name: &str) -> Option<Value> {
        intr.elements.get(&location)?.content().get_field(name)
    }

    fn children(intr: &TagIntrospector, location: Location) -> usize {
        let mut content = intr.elements[&location].content();
        loop {
            if let Content::Terms(e) = content {
                return e.children().len();
            } else if let Content::Source(e) = content {
                content = &e.body;
            } else if let Content::Located(e) = content {
                content = &e.body;
            } else if let Content::Styled(e) = content {
                content = &e.body;
            } else {
                panic!("not a set: {content:?}");
            }
        }
    }

    /// `lab/typst-original` probe `/dev/shm/qp/q.typ` without its outline.
    const PROBE: &str = "#set heading(numbering: \"1.\")\n#set math.equation(numbering: \"(1)\")\n#title[T]\n= H <h>\nPar one #emph[e] #strong[s] #link(\"https://x.y\")[l] #underline[u] #overline[o] #strike[k] #highlight[g] `raw`\n\n- a\n+ b\n/ t: d\n\n#quote[q]\n#figure(rect(), caption: [c]) <f>\n@f #footnote[fn]\n$ x $\n#divider()\n#metadata(1)\n#table([a])\n";

    fn table() -> Vec<(&'static str, Native, usize)> {
        vec![
            ("title", std_::native_title, 1),
            ("strong", std_::native_strong, 2),
            ("link", std_::native_link, 1),
            ("underline", std_::native_underline, 1),
            ("overline", std_::native_overline, 1),
            ("strike", std_::native_strike, 1),
            ("highlight", std_::native_highlight, 1),
            ("raw", std_::native_raw, 1),
            ("list", std_::native_list, 1),
            ("enum", std_::native_enum, 1),
            ("quote", std_::native_quote, 1),
            ("figure.caption", std_::native_figure_caption, 1),
            ("ref", std_::native_ref, 1),
            ("footnote.entry", std_::native_footnote_entry, 1),
            ("terms", std_::native_terms, 1),
            ("divider", std_::native_divider, 1),
            // Already equal before the correction; must stay equal.
            ("heading", std_::native_heading, 1),
            ("emph", std_::native_emph, 1),
            ("figure", std_::native_figure, 1),
            ("footnote", std_::native_footnote, 1),
            ("metadata", std_::native_metadata, 1),
            ("table", std_::native_table, 1),
        ]
    }

    #[test]
    fn parity_new_native_variants_are_locatable_and_carry_a_payload() {
        let highlight = Content::highlight_full(Content::text("g"), None, None, None);
        for content in [
            Content::title(Content::text("T")),
            Content::reference("f"),
            Content::divider(),
            Content::list_item(Content::text("a")),
            highlight,
        ] {
            let expected = !matches!(content, Content::ListItem(_));
            assert_eq!(is_locatable(&content), expected, "{content:?}");
            assert_eq!(
                matches!(extract_payload(&content), Some(ElementPayload::NativeElement)),
                expected,
                "{content:?}"
            );
        }
        let plain =
            Content::styled(Content::text("x"), crate::entities::style::Styles::new());
        assert!(!is_locatable(&plain));
        assert!(extract_payload(&plain).is_none());
    }

    #[test]
    fn parity_query_counts_follow_vanilla() {
        let intr = introspect(PROBE);
        for (name, call, expected) in table() {
            assert_eq!(found(&intr, name, call).len(), expected, "query({name})");
        }
    }

    #[test]
    fn parity_query_fields_func_and_document_order() {
        let intr = introspect(PROBE);
        let link = found(&intr, "link", std_::native_link)[0];
        assert_eq!(field(&intr, link, "dest"), Some(Value::Str("https://x.y".into())));
        let reference = found(&intr, "ref", std_::native_ref)[0];
        assert_eq!(
            field(&intr, reference, "target"),
            Some(Value::Label(crate::entities::label::Label("f".into())))
        );
        let raw = found(&intr, "raw", std_::native_raw)[0];
        assert_eq!(field(&intr, raw, "text"), Some(Value::Str("raw".into())));
        let list = found(&intr, "list", std_::native_list)[0];
        assert_eq!(children(&intr, list), 1);
        let entry = found(&intr, "footnote.entry", std_::native_footnote_entry)[0];
        assert!(matches!(field(&intr, entry, "note"), Some(Value::Content(_))));
        let caption = found(&intr, "figure.caption", std_::native_figure_caption)[0];
        assert!(matches!(field(&intr, caption, "body"), Some(Value::Content(_))));
        let highlight = found(&intr, "highlight", std_::native_highlight)[0];
        assert_eq!(intr.elements[&highlight].content().elem_name(), "highlight");
        let strongs = found(&intr, "strong", std_::native_strong);
        let bodies: Vec<_> = strongs
            .iter()
            .map(|at| intr.elements[at].content().plain_text())
            .collect();
        assert_eq!(bodies, ["s", "t"], "the term of a term list is its own strong");
        // Vanilla order of the same union (measured with the pinned oracle).
        let names = [
            "title",
            "heading",
            "emph",
            "strong",
            "link",
            "underline",
            "highlight",
            "raw",
            "list",
            "enum",
            "terms",
            "strong",
            "quote",
            "figure.caption",
            "ref",
            "footnote",
            "footnote.entry",
            "divider",
        ];
        let union = Selector::Or(
            table()
                .into_iter()
                .filter(|(name, ..)| {
                    !matches!(
                        *name,
                        "figure" | "metadata" | "table" | "overline" | "strike"
                    )
                })
                .map(|(name, call, _)| select(name, call))
                .collect(),
        );
        let order: Vec<_> = intr
            .query(&union)
            .iter()
            .map(|at| intr.elements[at].content().elem_name())
            .collect();
        assert_eq!(order, names);
    }

    #[test]
    fn parity_list_and_enum_groups_match_vanilla() {
        let intr = introspect(
            "- a\n- b\n\n- c\n\n- d\n  - n1\n  - n2\n- e\n\npara\n\n- f\n#block[\n- g\n- h\n]\n+ x\n+ y\n\n+ z\ntext\n+ w\n/ t1: d1\n/ t2: d2\n",
        );
        let sizes = |name, call| -> Vec<usize> {
            found(&intr, name, call)
                .into_iter()
                .map(|at| children(&intr, at))
                .collect()
        };
        assert_eq!(sizes("list", std_::native_list), [5, 2, 1, 2]);
        assert_eq!(sizes("enum", std_::native_enum), [3, 1]);
        assert_eq!(sizes("terms", std_::native_terms), [2]);
        assert_eq!(found(&intr, "strong", std_::native_strong).len(), 2);
    }

    fn realized(text: &str) -> TagIntrospector {
        let id = FileId::from_raw(NonZeroU16::new(1).unwrap());
        let doc = Doc {
            library: Library::new(),
            book: FontBook::new(),
            source: Source::new(id, text.to_string()).expect("valid Source test fixture"),
        };
        let module = eval_for_test(&doc, &doc.source).expect("valid document fixture");
        let (document, _) = crate::compiler::realize::realize_document(
            module.content().expect("content"),
            &doc,
            &doc.source,
            &crate::entities::element_registry::ElementRegistry::new(),
            &TagIntrospector::empty(),
            false,
            crate::compiler::eval::EvalTarget::Paged,
            crate::entities::compiler_features::Features::default(),
        );
        document.expect("realized document").introspector
    }

    #[test]
    fn labelled_nonlocatable_elements_are_queryable_and_stay_unreferenceable() {
        use crate::entities::label::Label;
        let intr = realized(
            "#block[B]<b>\n#h(0pt) #box[] <a>\n\n#sym.arrow<s>\nText <hey>\nText <hey>\n= H <h>\n",
        );
        let found = |name: &str| intr.query(&Selector::Label(Label(name.into())));
        let unrealized = introspect(
            "#block[B]<b>\n#h(0pt) #box[] <a>\n\n#sym.arrow<s>\nText <hey>\nText <hey>\n= H <h>\n",
        );
        for (name, count) in [("b", 1), ("a", 1), ("s", 1), ("hey", 2), ("h", 1)] {
            assert_eq!(found(name).len(), count, "query(<{name}>)");
            assert_eq!(
                unrealized.query(&Selector::Label(Label(name.into()))).len(),
                count,
                "unrealized query(<{name}>)"
            );
        }
        let arrow = found("s")[0];
        let Content::Label(labelled) = intr.elements[&arrow].content().source_body()
        else {
            panic!("the labelled symbol is its own occurrence");
        };
        assert_eq!(labelled.body.get_field("text"), Some(Value::Str("→".into())));
        for name in ["b", "a", "s", "hey"] {
            assert!(
                intr.unreferencable_label_kind(&Label(name.into())).is_some(),
                "<{name}> stays unreferenceable"
            );
        }
        assert!(intr.unreferencable_label_kind(&Label("h".into())).is_none());
        assert_eq!(
            intr.query(&Selector::Kind(
                crate::entities::element_kind::ElementKind::Heading
            ))
            .len(),
            1
        );
    }

    #[test]
    fn parity_located_occurrences_answer_locate_and_selectors() {
        let intr = introspect(PROBE);
        for (name, call, expected) in table() {
            let all = found(&intr, name, call);
            assert_eq!(all.len(), expected, "{name}");
            for at in all {
                assert!(intr.elements.contains_key(&at), "{name} has its content");
                let by_location = intr.query(&Selector::Location(at));
                assert_eq!(by_location, [at], "{name} locates itself");
            }
        }
    }
}

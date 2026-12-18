//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/infra/pipeline/tests.md
//! @prompt-hash 4011b077
//! @layer L3
//! @updated 2026-10-09
//!
//! Possui a suíte integrada anteriormente embutida em pipeline.rs. Conserva integralmente os oráculos e fixtures; somente a localização física muda. Exercita as fachadas públicas e os helpers internos por descendência do módulo. Não legitima alteração de código produtivo.

use super::*;

/// A diagnostic as text, for tests of L3, which cannot import the L2 catalog
/// (ADR-0133): text carried verbatim as `External` is shown as is; a keyed
/// message as `Key(arg, ...)`.
pub(crate) trait Described {
    fn described(&self) -> String;
    fn described_hints(&self) -> Vec<String>;
}

fn describe_message(message: &typst_core::entities::source_result::Message) -> String {
    use typst_core::entities::source_result::{MessageArg, MessageKey};
    match (message.key, message.args.as_slice()) {
        (MessageKey::External, [MessageArg::External(text)]) => text.clone(),
        _ => message.debug_description(),
    }
}

impl Described for typst_core::entities::source_result::SourceDiagnostic {
    fn described(&self) -> String {
        describe_message(&self.message)
    }

    fn described_hints(&self) -> Vec<String> {
        self.hints.iter().map(describe_message).collect()
    }
}
use std::num::NonZeroU16;
use typst_core::entities::file_id::FileId;
use typst_core::entities::font_book::FontBook;
use typst_core::entities::world_types::{
    Bytes, Datetime, FileError, FileResult, Font, Library,
};

#[test]
fn p1247_contexto_svg_filtra_pagina_e_posicao_homologa() {
    use typst_core::entities::label::Label;
    use typst_core::entities::layout_types::{Point, Pt};

    let mut doc = PagedDocument::new(vec![]);
    let p0 = Label("p0".to_string());
    let p1 = Label("p1".to_string());
    let sem_posicao = Label("sem-posicao".to_string());
    doc.extracted_label_pages.insert(p0.clone(), 1);
    doc.extracted_label_pages.insert(p1.clone(), 2);
    doc.extracted_label_pages.insert(sem_posicao.clone(), 1);
    doc.extracted_label_positions
        .insert(p0.clone(), Point { x: Pt(8.0), y: Pt(9.0) });
    doc.extracted_label_positions
        .insert(p1.clone(), Point { x: Pt(80.0), y: Pt(90.0) });

    let context = svg_destination_context_for_page(&doc, 1);
    assert!(context.id_for(&p0).is_some());
    assert!(context.id_for(&p1).is_none());
    assert!(context.id_for(&sem_posicao).is_none());
}

// MockWorld mínimo para smoke test — source única.
struct MockWorld {
    library: Library,
    book: FontBook,
    source: Source,
}
impl World for MockWorld {
    fn library(&self) -> &Library {
        &self.library
    }
    fn book(&self) -> &FontBook {
        &self.book
    }
    fn main(&self) -> FileId {
        self.source.id()
    }
    fn source(&self, id: FileId) -> FileResult<Source> {
        if id == self.source.id() {
            Ok(self.source.clone())
        } else {
            Err(FileError::NotFound(Default::default()))
        }
    }
    fn file(&self, _: FileId) -> FileResult<Bytes> {
        Err(FileError::NotFound(Default::default()))
    }
    fn font(&self, _: usize) -> Option<Font> {
        None
    }
    fn today(
        &self,
        _: Option<typst_core::entities::duration::Duration>,
    ) -> Option<Datetime> {
        None
    }
}

fn mock_world(src: &str) -> MockWorld {
    let id = FileId::from_raw(NonZeroU16::new(1).unwrap());
    let source = Source::new(id, src.to_string()).expect("valid Source test fixture");
    MockWorld {
        library: Library::new(),
        book: FontBook::new(),
        source,
    }
}

#[test]
fn p1462_pipeline_collects_svg_pretty_and_empty_set_is_neutral() {
    for (source, expected) in [
        ("#set format.svg(pretty: true)\nHello", true),
        ("#set format.svg()\nHello", false),
        ("#set format.svg(pretty: true)\n#set format.svg()\nHello", true),
        ("#set format.svg(pretty: true)\n#set format.svg(pretty: false)\nHello", false),
        ("#set format.svg(pretty: false)\n#set format.svg(pretty: true)\nHello", true),
    ] {
        let world = mock_world(source);
        let mut timings = Timings::default();
        let (result, _) = compile_to_paged_document_full_error(
            &world,
            &world.source,
            false,
            &mut timings,
        );

        assert_eq!(result.unwrap().format_options.svg.pretty, expected);
    }
}

#[test]
fn p1462_pipeline_rejects_nested_format_set_rule() {
    let world = mock_world("#block[\n#set format.svg(pretty: true)\nNested\n]");
    let mut timings = Timings::default();
    let (result, _) =
        compile_to_paged_document_full_error(&world, &world.source, false, &mut timings);

    assert!(result
        .unwrap_err()
        .iter()
        .any(|error| { error.described().contains("FormatRuleInContainer") }));
}

#[test]
fn p1462_set_rule_diagnostics_are_explicit() {
    for (source, expected) in [
        ("#set format.svg(true)", "UnexpectedArgument"),
        ("#set format.svg(unknown: true)", "UnexpectedNamedArgument(unknown)"),
        ("#set format.svg(pretty: true, pretty: false)", "DuplicateArgument(pretty)"),
        ("#set format.svg(pretty: 1)", "ExpectedFound(boolean, integer)"),
    ] {
        let world = mock_world(source);
        let mut timings = Timings::default();
        let (result, _) = compile_to_paged_document_full_error(
            &world,
            &world.source,
            false,
            &mut timings,
        );

        assert!(result
            .unwrap_err()
            .iter()
            .any(|error| error.described().contains(expected)));
    }
}

#[test]
fn p1462_format_svg_cannot_be_constructed_manually() {
    let world = mock_world("#format.svg()");
    let mut timings = Timings::default();
    let (result, _) =
        compile_to_paged_document_full_error(&world, &world.source, false, &mut timings);

    assert!(result
        .unwrap_err()
        .iter()
        .any(|error| error.described() == "CannotBeConstructedManually"));
}

#[test]
fn p1462_external_svg_observes_document_and_caller_precedence() {
    fn render(source: &str, pretty_override: Option<bool>) -> String {
        let world = mock_world(source);
        let (result, _, _) =
            compile_to_svg_string_with_timings_full_error_and_features_and_pretty_override(
                &world,
                &world.source,
                false,
                typst_core::entities::compiler_features::Features::default(),
                pretty_override,
            );
        result.unwrap()
    }

    let body = "#rect(width: 10pt, height: 10pt)";
    let document_pretty =
        render("#set format.svg(pretty: true)\n#rect(width: 10pt, height: 10pt)", None);
    let caller_compact = render(
        "#set format.svg(pretty: true)\n#rect(width: 10pt, height: 10pt)",
        Some(false),
    );
    let default_compact = render(body, None);
    let caller_pretty = render(body, Some(true));

    assert!(document_pretty.contains("\n  <"));
    assert!(caller_pretty.contains("\n  <"));
    assert!(!caller_compact.contains("\n  <"));
    assert!(!default_compact.contains("\n  <"));
}

#[test]
fn context_result_keeps_show_rule_protection() {
    let text = |source: &str| {
        let world = mock_world(source);
        let mut timings = Timings::default();
        let (result, _) = compile_to_paged_document_full_error(
            &world,
            &world.source,
            false,
            &mut timings,
        );
        result
            .unwrap_or_else(|errors| panic!("{source}: {errors:?}"))
            .plain_text()
    };
    for (source, control) in [
        ("#show quote: it => context it\n#quote[a]", "#quote[a]"),
        ("#show quote: it => context [#it #it]\n#quote[a]", "#quote[a] #quote[a]"),
        ("#show quote: it => context context it\n#quote[a]", "#quote[a]"),
        (
            "#show heading: it => context it\n= A\n#context query(heading).len()",
            "= A\n#context query(heading).len()",
        ),
        ("#show strong: it => context it\n*a*", "*a*"),
        ("#show table: it => context it\n#table[a]", "#table[a]"),
        ("#show figure: it => context it\n#figure[a]", "#figure[a]"),
    ] {
        assert_eq!(text(source), text(control), "{source}");
    }
    let world = mock_world("#show quote: it => context quote[b]\n#quote[a]");
    let mut timings = Timings::default();
    let (result, _) =
        compile_to_paged_document_full_error(&world, &world.source, false, &mut timings);
    let errors = result.unwrap_err();
    assert!(
        errors.iter().any(|error| error.message.key
            == typst_core::entities::source_result::MessageKey::MaxShowRuleDepth),
        "{errors:?}"
    );
}

#[test]
fn p1339_filtered_context_waits_for_later_contextual_update() {
    let world = mock_world(
        "#let c = counter(heading.where(level: 1))\n#context assert.eq(c.final(), (3,))\n#context c.update(3)",
    );
    let mut timings = Timings::default();
    let (result, _) =
        compile_to_paged_document_full_error(&world, &world.source, false, &mut timings);
    assert!(result.is_ok(), "{result:?}");
}

#[test]
fn p1339_filtered_context_does_not_discard_independent_error() {
    let world = mock_world(
        "#let c = counter(heading.where(level: 1))\n#context panic(\"independent\")\n#context c.final()",
    );
    let mut timings = Timings::default();
    let (result, _) =
        compile_to_paged_document_full_error(&world, &world.source, false, &mut timings);
    assert!(result
        .unwrap_err()
        .iter()
        .any(|error| error.described().contains("independent")));
}

#[test]
fn single_evaluation_recipe_context_ids_do_not_collide_with_captured_content() {
    let world = mock_world(
        "#let cached = [#context [Captured]]\n#show heading: it => [#cached #context [Generated]]\n= Original",
    );
    let mut timings = Timings::default();
    let (result, _) =
        compile_to_paged_document_full_error(&world, &world.source, false, &mut timings);
    let text = result
        .expect("distinct contextual producers must execute")
        .plain_text();
    assert!(text.contains("Captured") && text.contains("Generated"), "{text:?}");
}

#[test]
fn single_evaluation_context_query_sees_original_and_generated() {
    let world = mock_world(
        "#show heading.where(level: 1): it => heading(level: 2)[Generated]\n= Original\n#context query(heading).map(it => it.body).join([ | ])",
    );
    let mut timings = Timings::default();
    let (result, _) =
        compile_to_paged_document_full_error(&world, &world.source, false, &mut timings);
    let text = result.expect("contextual query must render").plain_text();
    assert!(text.contains("Original | Generated"), "{text:?}");
}

#[test]
fn shown_elements_introspect_only_their_product() {
    for page in ["", "#set page(numbering: \"1\")\n"] {
        for source in [
            "#show par: it => it\ntext #box[= A]\n\n#context assert.eq(query(heading).len(), 1)",
            "#show quote: it => it\n#set heading(numbering: \"1.\")\n= A <a>\n@a #quote[*x*]\n\n#context assert.eq(query(strong).len(), 1)",
            "#show quote: none\n#quote[*x*]\n\n#context assert.eq(query(strong).len(), 0)",
            "#let c = counter(\"c\")\n#show quote: it => it + it\n#quote[#c.step()]\n\n#context assert.eq(c.final(), (2,))",
            "#show figure: it => it.body\n#figure([*x*], caption: [*c*])\n\n#context assert.eq(query(strong).len(), 1)",
            "#set math.equation(numbering: \"(1)\")\n#show box: it => [p #it]\n#box[$ x $ <e>] @e",
            "#show heading: it => strong(it)\n#set heading(numbering: \"1.\")\n= B <b>\n@b\n\n#context assert.eq(query(<b>).len(), 1)",
            "#show footnote: none\na#footnote[*x*]\n\n#context assert.eq(query(strong).len(), 1)",
            "#show footnote: it => [p#it]\n= A <a>\n#set heading(numbering: \"1.\")\n= B <b>\n@b a#footnote[*x*]\n\n#context assert.eq(query(strong).len(), 1)",
        ] {
            let world = mock_world(&format!("{page}{source}"));
            let (result, _) = compile_to_paged_document_full_error(
                &world,
                &world.source,
                false,
                &mut Timings::default(),
            );
            if let Err(errors) = result {
                panic!("{page}{source}: {errors:?}");
            }
        }
    }
}

#[test]
fn p1406_show_outline_entry_direto_realiza_entries() {
    let world = mock_world(concat!(
        "#set heading(numbering: \"1.\")\n",
        "#show outline.entry: it => [CUSTOM #(it.level): #it.body()]\n",
        "#outline(title: none)\n\n= Alpha\n== Beta\n",
    ));
    let mut timings = Timings::default();
    let (result, _) =
        compile_to_paged_document_full_error(&world, &world.source, false, &mut timings);
    let text = result.expect("P1406 deve aceitar o seletor direto").plain_text();
    assert!(text.contains("CUSTOM 1") && text.contains("Alpha"), "{text:?}");
    assert!(text.contains("CUSTOM 2") && text.contains("Beta"), "{text:?}");
    assert!(!text.contains("Contents"), "title: none deve omitir título: {text:?}");
}

#[test]
fn p1406_where_filtra_level_da_entry_gerada() {
    let world = mock_world(concat!(
        "#set heading(numbering: \"1.\")\n",
        "#show outline.entry.where(level: 2): it => [SECOND: #it.body()]\n",
        "#outline(title: none)\n\n= Alpha\n== Beta\n",
    ));
    let mut timings = Timings::default();
    let (result, _) =
        compile_to_paged_document_full_error(&world, &world.source, false, &mut timings);
    let text = result.expect("P1406 where deve compilar").plain_text();
    assert_eq!(text.matches("SECOND").count(), 1, "{text:?}");
    assert!(text.contains("SECOND") && text.contains("Beta"), "{text:?}");
}

#[test]
fn p1406_snapshot_de_show_e_lexical_por_outline() {
    let world = mock_world(concat!(
        "#set heading(numbering: \"1.\")\n",
        "#outline(title: none)\n",
        "#show outline.entry: it => [CUSTOM: #it.body()]\n",
        "#outline(title: none)\n\n= Alpha\n",
    ));
    let mut timings = Timings::default();
    let (result, _) =
        compile_to_paged_document_full_error(&world, &world.source, false, &mut timings);
    let text = result.expect("P1406 lexical deve compilar").plain_text();
    assert_eq!(text.matches("CUSTOM").count(), 1, "{text:?}");
}

#[test]
fn p1406_parent_existe_somente_durante_realizacao() {
    let world = mock_world(concat!(
        "#set heading(numbering: \"1.\")\n",
        "#show outline.entry: it => it.indented(it.prefix(), it.body())\n",
        "#outline(title: none, indent: 2em)\n\n= Alpha\n== Beta\n",
    ));
    let mut timings = Timings::default();
    let (result, _) =
        compile_to_paged_document_full_error(&world, &world.source, false, &mut timings);
    let text = result.expect("parent P1406 deve existir durante show").plain_text();
    assert!(text.contains("Alpha") && text.contains("Beta"), "{text:?}");
}

#[test]
fn p1406_alias_preserva_identidade_do_seletor() {
    let world = mock_world(concat!(
        "#let entry-kind = outline.entry\n",
        "#show entry-kind: it => [ALIAS #it.body()]\n",
        "#outline(title: none)\n\n= Alpha\n",
    ));
    let mut timings = Timings::default();
    let (result, _) =
        compile_to_paged_document_full_error(&world, &world.source, false, &mut timings);
    let text = result.expect("alias deve conservar identidade nativa").plain_text();
    assert_eq!(text.matches("ALIAS").count(), 1, "{text:?}");
}

#[test]
fn p1406_query_nao_duplica_e_contexto_nao_pula_realizacao() {
    let world = mock_world(concat!(
        "#show outline.entry: it => [ENTRY #it.body()]\n",
        "#outline(title: none)\n\n= Alpha\n",
        "#context assert.eq(query(outline.entry).len(), 1)\n",
    ));
    let mut timings = Timings::default();
    let (result, _) =
        compile_to_paged_document_full_error(&world, &world.source, false, &mut timings);
    let text = result.expect("query deve manter uma entry").plain_text();
    assert_eq!(text.matches("ENTRY").count(), 1, "{text:?}");
}

fn readiness_outline_query_fixture(rule: &str, outlines: usize, hidden: bool) {
    let source = format!(
        "{rule}{}= Alpha\n#context assert.eq(query(outline.entry).len(), {outlines})\n",
        "#outline(title: none)\n".repeat(outlines),
    );
    let world = mock_world(&source);
    let mut timings = Timings::default();
    let (result, _) =
        compile_to_paged_document_full_error(&world, &world.source, false, &mut timings);
    let doc = result.expect("actual Entry query membership");
    let text = doc.plain_text();
    assert_eq!(
        text.matches("Alpha").count(),
        if hidden { 1 } else { outlines + 1 },
        "{text:?}"
    );
    if !hidden {
        assert!(text.contains('.') && text.contains('1'), "default fill/page: {text:?}");
    }
}

#[test]
fn readiness_outline_query_default_entry() {
    readiness_outline_query_fixture("", 1, false);
}

#[test]
fn readiness_outline_query_style_entry() {
    readiness_outline_query_fixture(
        "#show outline.entry: set text(fill: red)\n",
        1,
        false,
    );
}

#[test]
fn readiness_outline_query_identity_entry() {
    readiness_outline_query_fixture("#show outline.entry: it => it\n", 1, false);
}

#[test]
fn readiness_outline_query_hidden_entry() {
    readiness_outline_query_fixture("#show outline.entry: none\n", 1, true);
}

#[test]
fn readiness_outline_query_distinct_entries_are_preserved() {
    readiness_outline_query_fixture("", 2, false);
}

#[test]
fn p1406_default_emite_link_interno() {
    let world = mock_world("#outline(title: none)\n\n= Alpha\n");
    let mut timings = Timings::default();
    let (result, _) =
        compile_to_paged_document_full_error(&world, &world.source, false, &mut timings);
    let doc = result.expect("outline default deve compilar");
    assert!(format!("{:?}", doc.pages).contains("Destination"));
}

#[test]
fn p1406_depth_e_outlined_filtram_entries_realizadas() {
    let world = mock_world(concat!(
        "#show outline.entry: it => [ENTRY #(it.level): #it.body()]\n",
        "#outline(title: none, depth: 1)\n",
        "#heading(outlined: false)[Hidden]\n",
        "= Visible\n",
        "== Deep\n",
    ));
    let mut timings = Timings::default();
    let (result, _) =
        compile_to_paged_document_full_error(&world, &world.source, false, &mut timings);
    let text = result.expect("filtros P1406 devem compilar").plain_text();
    assert_eq!(text.matches("ENTRY").count(), 1, "{text:?}");
    assert!(text.contains("ENTRY 1") && text.contains("Visible"), "{text:?}");
}

#[test]
fn p1407_repeat_em_box_fr_multiplica_sem_duplicar_siblings() {
    let world = mock_world(concat!(
        "#set page(width: 180pt, height: auto, margin: 20pt)\n",
        "A#box(width: 100pt, repeat(\".\", gap: 2pt, justify: false))B\n",
    ));
    let mut timings = Timings::default();
    let (result, _) =
        compile_to_paged_document_full_error(&world, &world.source, false, &mut timings);
    let text = result.expect("repeat P1407 deve compilar").plain_text();
    assert_eq!(text.matches('A').count(), 1, "{text:?}");
    assert_eq!(text.matches('B').count(), 1, "{text:?}");
    assert!(text.matches('.').count() > 10, "{text:?}");
}

#[test]
fn p1407_repeat_responde_a_largura_finita() {
    let compile = |width: usize| {
        let world = mock_world(&format!(
            "#set page(width: 300pt, height: auto, margin: 20pt)\nA#box(width: {width}pt, repeat(\".\", gap: 2pt, justify: false))B\n"
        ));
        let mut timings = Timings::default();
        compile_to_paged_document_full_error(&world, &world.source, false, &mut timings)
            .0
            .expect("largura P1407 deve compilar")
            .plain_text()
            .matches('.')
            .count()
    };
    let narrow = compile(120);
    let wide = compile(240);
    assert!(narrow > 1 && wide > narrow, "narrow={narrow}, wide={wide}");
}

fn p1407_destination_dot_count(items: &[FrameItem]) -> usize {
    items
        .iter()
        .map(|item| match item {
            FrameItem::Link {
                target: typst_core::entities::layout_types::LinkTarget::Destination(_),
                items,
                ..
            } => frame_items_text(items).matches('.').count(),
            FrameItem::Group { items, .. }
            | FrameItem::Link { items, .. }
            | FrameItem::TextReplacement { items, .. }
            | FrameItem::Semantic { items, .. } => p1407_destination_dot_count(items),
            FrameItem::TextSeparator { .. }
            | FrameItem::Text { .. }
            | FrameItem::TextShaped { .. }
            | FrameItem::Line { .. }
            | FrameItem::Glyph { .. }
            | FrameItem::Image { .. }
            | FrameItem::Shape { .. } => 0,
        })
        .sum()
}

#[test]
fn p1407_outline_expande_fill_dentro_do_link() {
    let world = mock_world(concat!(
        "#set page(width: 240pt, height: auto, margin: 20pt)\n",
        "#set heading(numbering: \"1.\")\n",
        "#outline(title: none)\n\n= Alpha\n",
    ));
    let mut timings = Timings::default();
    let (result, _) =
        compile_to_paged_document_full_error(&world, &world.source, false, &mut timings);
    let doc = result.expect("outline P1407 deve compilar");
    let dots: usize = doc
        .pages
        .iter()
        .map(|page| p1407_destination_dot_count(&page.items))
        .sum();
    assert!(dots > 10, "fill dentro do link tem somente {dots} pontos");
}

#[test]
fn p1407_repeat_degenerado_e_extremo_permanecem_limitados() {
    let compile = |source: &str| {
        let world = mock_world(source);
        let mut timings = Timings::default();
        compile_to_paged_document_full_error(&world, &world.source, false, &mut timings)
            .0
            .expect("caso limitado P1407 deve compilar")
            .plain_text()
    };
    let oversized = compile(concat!(
        "#set page(width: 100pt, height: auto, margin: 10pt)\n",
        "A#box(width: 1pt, repeat(\"LONG\", justify: true))B\n",
    ));
    assert_eq!(oversized.matches("LONG").count(), 1, "{oversized:?}");

    let capped = compile(concat!(
        "#set page(width: 100100pt, height: auto, margin: 10pt)\n",
        "A#box(width: 100000pt, repeat(\".\", gap: 0pt, justify: false))B\n",
    ));
    assert_eq!(capped.matches('.').count(), 1000);
}

fn p1407_dot_positions(items: &[FrameItem], positions: &mut Vec<f64>) {
    fractional_text_world_positions(
        items,
        typst_core::entities::layout_types::TransformMatrix::identity(),
        &mut |text, x, _y| {
            if text == "." {
                positions.push(x);
            }
        },
    );
}

#[test]
fn p1407_justify_distribui_residuo_sem_criar_copia() {
    let compile = |justify: bool| {
        let world = mock_world(&format!(
            "#set page(width: 180pt, height: auto, margin: 20pt)\nA#box(width: 101pt, repeat(\".\", gap: 7pt, justify: {justify}))B\n"
        ));
        let mut timings = Timings::default();
        let doc = compile_to_paged_document_full_error(
            &world,
            &world.source,
            false,
            &mut timings,
        )
        .0
        .expect("justify P1407 deve compilar");
        let mut positions = Vec::new();
        for page in &doc.pages {
            p1407_dot_positions(&page.items, &mut positions);
        }
        positions
    };
    let fixed = compile(false);
    let justified = compile(true);
    assert_eq!(fixed.len(), justified.len());
    assert!(fixed.len() > 1);
    assert!(
        justified.last().unwrap() > fixed.last().unwrap(),
        "fixed={fixed:?}, justified={justified:?}"
    );
}

fn p1502_compile_paged(source: &str) -> PagedDocument {
    let world = mock_world(source);
    let mut timings = Timings::default();
    compile_to_paged_document_full_error(&world, &world.source, false, &mut timings)
        .0
        .expect("sonda P1502 deve compilar")
}

#[test]
fn p1502_repeat_com_prefixo_preserva_controle_sem_prefixo() {
    let page = "#set page(width: 180pt, height: auto, margin: 20pt)\n";
    let without_prefix = p1502_compile_paged(&format!(
        "{page}#box(width: 100pt, repeat(\".\", gap: 2pt, justify: false))B\n"
    ))
    .plain_text();
    let with_prefix = p1502_compile_paged(&format!(
        "{page}A#box(width: 100pt, repeat(\".\", gap: 2pt, justify: false))B\n"
    ))
    .plain_text();

    let expected_dots = without_prefix.matches('.').count();
    assert!(expected_dots > 1, "{without_prefix:?}");
    assert_eq!(without_prefix.matches('B').count(), 1, "{without_prefix:?}");
    assert_eq!(with_prefix.matches('.').count(), expected_dots, "{with_prefix:?}");
    assert_eq!(with_prefix.matches('A').count(), 1, "{with_prefix:?}");
    assert_eq!(with_prefix.matches('B').count(), 1, "{with_prefix:?}");
}

#[test]
fn p1502_duas_boxes_fr_expandem_repeats_sem_deslocar_suffix_duas_vezes() {
    let page = "#set page(width: 220pt, height: auto, margin: 10pt)\n";
    let compile = |body: &str| {
        let doc = p1502_compile_paged(&format!("{page}{body}\n"));
        let text = doc.plain_text();
        let items = &doc.pages.first().expect("página P1502").items;
        let middle_x = p1408_text_x(items, "M").expect("separador M deve existir");
        let suffix_x = p1408_text_x(items, "B").expect("suffix B deve existir");
        (text, middle_x, suffix_x)
    };
    let (_, control_middle_x, control_suffix_x) =
        compile("A#box(width: 1fr)[.]M#box(width: 1fr)[:]B");
    let (text, middle_x, suffix_x) = compile(concat!(
        "A#box(width: 1fr, repeat(\".\", gap: 2pt, justify: false))M",
        "#box(width: 1fr, repeat(\":\", gap: 2pt, justify: false))B",
    ));

    for marker in ['A', 'M', 'B'] {
        assert_eq!(text.matches(marker).count(), 1, "{marker}: {text:?}");
    }
    assert!(text.matches('.').count() > 1, "{text:?}");
    assert!(text.matches(':').count() > 1, "{text:?}");
    assert!(
        (middle_x - control_middle_x).abs() < 0.05,
        "middle={middle_x}, control={control_middle_x}"
    );
    assert!(
        (suffix_x - control_suffix_x).abs() < 0.05,
        "suffix={suffix_x}, control={control_suffix_x}"
    );
}

#[test]
fn p1502_box_de_body_bloco_nao_consume_repeat_pendente_anterior() {
    let page = "#set page(width: 180pt, height: auto, margin: 20pt)\n";
    let repeat = "#box(width: 80pt, repeat(\".\", gap: 2pt, justify: false))";
    let control = p1502_compile_paged(&format!("{page}{repeat}B\n")).plain_text();
    let with_block_box = p1502_compile_paged(&format!(
        "{page}{repeat}#box(rect(width: 1pt, height: 1pt))B\n"
    ))
    .plain_text();

    let expected_dots = control.matches('.').count();
    assert!(expected_dots > 1, "{control:?}");
    assert_eq!(with_block_box.matches('.').count(), expected_dots, "{with_block_box:?}");
    assert_eq!(with_block_box.matches('B').count(), 1, "{with_block_box:?}");
}

#[test]
fn p1502_box_aninhada_preserva_repeat_e_prefixos() {
    let control = p1502_compile_paged(concat!(
        "#set page(width: 220pt, height: auto, margin: 20pt)\n",
        "#box(width: 80pt, repeat(\".\", gap: 2pt, justify: false))B\n",
    ))
    .plain_text();
    let text = p1502_compile_paged(concat!(
        "#set page(width: 220pt, height: auto, margin: 20pt)\n",
        "A#box(width: 120pt)[X#box(width: 80pt, repeat(\".\", gap: 2pt, justify: false))Y]B\n",
    ))
    .plain_text();

    for marker in ['A', 'X', 'Y', 'B'] {
        assert_eq!(text.matches(marker).count(), 1, "{marker}: {text:?}");
    }
    let expected_dots = control.matches('.').count();
    assert!(expected_dots > 1, "{control:?}");
    assert_eq!(text.matches('.').count(), expected_dots, "{text:?}");
}

#[allow(deprecated)]
fn fractional_text_world_positions(
    items: &[FrameItem],
    matrix: typst_core::entities::layout_types::TransformMatrix,
    visit: &mut impl FnMut(&str, f64, f64),
) {
    use typst_core::entities::layout_types::TransformMatrix;
    for item in items {
        match item {
            FrameItem::Text { pos, text, .. }
            | FrameItem::TextShaped { pos, text, .. } => {
                let (x, y) = matrix.apply(pos.x.0, pos.y.0);
                visit(text.as_str(), x, y);
            }
            FrameItem::Group { pos, matrix: local, items, .. } => {
                let next = matrix
                    .concat(&TransformMatrix::translate(pos.x.0, pos.y.0))
                    .concat(local);
                fractional_text_world_positions(items, next, visit);
            }
            FrameItem::Link { items, .. }
            | FrameItem::TextReplacement { items, .. }
            | FrameItem::Semantic { items, .. } => {
                fractional_text_world_positions(items, matrix, visit);
            }
            FrameItem::TextSeparator { .. }
            | FrameItem::Line { .. }
            | FrameItem::Glyph { .. }
            | FrameItem::Image { .. }
            | FrameItem::Shape { .. } => {}
        }
    }
}

fn p1408_text_x(items: &[FrameItem], needle: &str) -> Option<f64> {
    let mut found = None;
    fractional_text_world_positions(
        items,
        typst_core::entities::layout_types::TransformMatrix::identity(),
        &mut |text, x, _y| {
            if found.is_none() && text.contains(needle) {
                found = Some(x);
            }
        },
    );
    found
}

#[test]
fn fractional_position_observers_compose_group_translation_and_matrix() {
    use typst_core::entities::layout_types::{Point, Pt, TransformMatrix};
    let doc =
        p1502_compile_paged("#set page(width: 180pt, height: auto, margin: 10pt)\n.\n");
    let original =
        p1408_text_x(&doc.pages[0].items, ".").expect("original source dot must exist");
    let wrapped = vec![FrameItem::Group {
        paint_root: false,
        pos: Point { x: Pt(10.0), y: Pt(20.0) },
        matrix: TransformMatrix::scale(2.0, 3.0),
        clip_mask: None,
        inner_width: 160.0,
        inner_height: 40.0,
        items: doc.pages[0].items.clone(),
    }];
    let expected = 10.0 + 2.0 * original;
    let actual = p1408_text_x(&wrapped, ".").expect("nested source dot must survive");
    assert!((actual - expected).abs() < 1e-8, "actual={actual}, expected={expected}");
    let mut dots = Vec::new();
    p1407_dot_positions(&wrapped, &mut dots);
    assert_eq!(dots.len(), 1);
    assert!((dots[0] - expected).abs() < 1e-8);
}

fn p1408_compile_positions(source: &str) -> (f64, Option<f64>) {
    let world = mock_world(source);
    let mut timings = Timings::default();
    let doc =
        compile_to_paged_document_full_error(&world, &world.source, false, &mut timings)
            .0
            .expect("box fracionária P1408 deve compilar");
    let items = &doc.pages[0].items;
    (p1408_text_x(items, "B").expect("suffix B deve existir"), p1408_text_x(items, "Y"))
}

#[test]
fn p1408_um_fr_e_fr_negativo_isolado_ocupam_restante() {
    let prefix = "#set page(width: 180pt, height: auto, margin: 10pt)\n";
    let (one_b, _) = p1408_compile_positions(&format!("{prefix}A#box(width: 1fr)[X]B\n"));
    let (negative_b, _) =
        p1408_compile_positions(&format!("{prefix}A#box(width: -1fr)[X]B\n"));
    assert!(one_b > 150.0, "one_b={one_b}");
    assert!((one_b - negative_b).abs() < 0.01, "one={one_b}, negative={negative_b}");
}

#[test]
fn p1408_zero_fr_nao_recebe_restante() {
    let (suffix, _) = p1408_compile_positions(concat!(
        "#set page(width: 180pt, height: auto, margin: 10pt)\n",
        "A#box(width: 0fr)[X]B\n",
    ));
    assert!(suffix < 40.0, "suffix={suffix}");
}

#[test]
fn p1408_duas_caixas_preservam_razao_um_para_dois() {
    let (suffix, middle) = p1408_compile_positions(concat!(
        "#set page(width: 180pt, height: auto, margin: 10pt)\n",
        "A#box(width: 1fr)[X]#box(width: 2fr)[Y]B\n",
    ));
    let middle = middle.expect("body Y deve existir");
    assert!(
        (middle - 65.533).abs() < 0.05,
        "middle={middle}, esperado interno=65.533 (PDF vanila=66.274)"
    );
    assert!(suffix > 150.0, "suffix={suffix}");
}

#[test]
fn p1408_soma_zero_termina_sem_distribuicao() {
    let (suffix, _) = p1408_compile_positions(concat!(
        "#set page(width: 180pt, height: auto, margin: 10pt)\n",
        "A#box(width: 1fr)[X]#box(width: -1fr)[Y]B\n",
    ));
    assert!(suffix < 50.0, "suffix={suffix}");
}

#[test]
fn p1408_height_fracionaria_permanece_rejeitada() {
    let world = mock_world("#box(height: 1fr)[X]\n");
    let mut timings = Timings::default();
    let result =
        compile_to_paged_document_full_error(&world, &world.source, false, &mut timings)
            .0;
    let errors = result.expect_err("height fracionária deve continuar fora do contrato");
    let message = &errors[0].message;
    assert_eq!(message.key.name(), "ExpectedFound");
    assert_eq!(
        message.args,
        vec![
            typst_core::entities::source_result::MessageArg::Types(vec![
                "relative length".into(),
                "auto".into()
            ]),
            typst_core::entities::source_result::MessageArg::Type("fraction".into()),
        ]
    );
}

#[test]
fn p1340_selected_context_preserves_page_numbering_relayout() {
    let world = mock_world(
        "#set page(numbering: (current, total) => [V#current/#total])\n#let c = counter(heading.where())\n#context c.final()\nTexto",
    );
    let (result, _) = compile_to_paged_document_full_error(
        &world,
        &world.source,
        false,
        &mut Timings::default(),
    );
    let document = result.unwrap();
    assert_eq!(frame_items_text(&document.pages[0].foreground), "V1/1");
}

#[test]
fn p1340_reused_unselected_context_keeps_legacy_result() {
    let world = mock_world("#let x = context [x]\n#x #x");
    let (result, _) = compile_to_paged_document_full_error(
        &world,
        &world.source,
        false,
        &mut Timings::default(),
    );
    assert!(result.is_ok(), "{result:?}");
}

#[test]
fn p1340_discovery_keeps_legacy_context_options() {
    let world = mock_world("#context [legacy]");
    let options = context_stabilization::discovered_options_for_test(
        &world,
        &world.source,
        typst_core::entities::compiler_features::Features::html(),
    );
    assert!(!options.is_empty());
    assert!(options.into_iter().all(|(full_error, features)| !full_error
        && features == typst_core::entities::compiler_features::Features::default()));
}

fn frame_items_text(items: &[FrameItem]) -> String {
    let mut out = String::new();
    for item in items {
        match item {
            FrameItem::Text { text, .. } | FrameItem::TextShaped { text, .. } => {
                out.push_str(text)
            }
            FrameItem::Group { items, .. }
            | FrameItem::Link { items, .. }
            | FrameItem::TextReplacement { items, .. }
            | FrameItem::Semantic { items, .. } => out.push_str(&frame_items_text(items)),
            FrameItem::TextSeparator { .. }
            | FrameItem::Line { .. }
            | FrameItem::Glyph { .. }
            | FrameItem::Image { .. }
            | FrameItem::Shape { .. } => {}
        }
    }
    out
}

fn contains_bold_text(items: &[FrameItem], expected: &str) -> bool {
    items.iter().any(|item| match item {
        FrameItem::Text { text, style, .. }
        | FrameItem::TextShaped { text, style, .. } => text == expected && style.bold,
        FrameItem::Group { items, .. }
        | FrameItem::Link { items, .. }
        | FrameItem::TextReplacement { items, .. }
        | FrameItem::Semantic { items, .. } => contains_bold_text(items, expected),
        FrameItem::TextSeparator { .. }
        | FrameItem::Line { .. }
        | FrameItem::Glyph { .. }
        | FrameItem::Image { .. }
        | FrameItem::Shape { .. } => false,
    })
}

#[test]
fn eval_to_module_retorna_modulo_e_sem_warnings() {
    let w = mock_world("Olá");
    let source = w.source.clone();
    let (result, warnings) = eval_to_module_with_sink(&w, &source);
    assert!(result.is_ok());
    assert!(warnings.is_empty());
}

#[test]
fn eval_to_module_ficheiro_vazio_emite_warning() {
    let w = mock_world("");
    let source = w.source.clone();
    let (result, warnings) = eval_to_module_with_sink(&w, &source);
    assert!(result.is_ok());
    assert_eq!(warnings.len(), 1, "pilot do Passo 106 emite warning para ficheiro vazio");
}

#[test]
fn compile_to_pdf_bytes_produz_pdf_valido() {
    let w = mock_world("Texto de teste");
    let source = w.source.clone();
    let (result, _warnings) = compile_to_pdf_bytes(
        &w,
        &source,
        StreamMode::Verbose,
        crate::export::PdfTags::Enabled,
    );
    let pdf = result.expect("compilação deve ter sucesso");
    assert!(!pdf.is_empty(), "bytes PDF devem existir");
    assert_eq!(&pdf[..5], b"%PDF-", "header PDF esperado");
}

#[test]
fn p1159_callback_de_page_numbering_chega_a_margem() {
    let w =
        mock_world("#set page(numbering: (current, total) => [V#current/#total])\nTexto");
    let source = w.source.clone();
    let mut timings = Timings::default();
    let (result, _) =
        compile_to_paged_document_full_error(&w, &source, false, &mut timings);
    let doc = result.expect("callback de numbering deve compilar");
    let margin = frame_items_text(&doc.pages[0].foreground);
    assert_eq!(margin, "V1/1");
}

#[test]
fn p1486_pipeline_transporta_numero_logico_realizado() {
    let w = mock_world(
        "#set page(numbering: \"1\")\n#counter(page).update(10)\nOne\n#pagebreak()\nTwo\n#pagebreak()\nThree\n#pagebreak()\nFour",
    );
    let source = w.source.clone();
    let mut timings = Timings::default();
    let (result, _) =
        compile_to_paged_document_full_error(&w, &source, false, &mut timings);
    let doc = result.expect("numeração lógica deve realizar");
    assert_eq!(
        doc.pages.iter().map(|page| page.logical_number).collect::<Vec<_>>(),
        [10, 11, 12, 13]
    );
    assert_eq!(
        doc.pages
            .iter()
            .map(|page| frame_items_text(&page.foreground))
            .collect::<Vec<_>>(),
        ["10", "11", "12", "13"],
        "a margem impressa deve usar o mesmo contador lógico do label PDF",
    );
}

#[test]
fn p1486_margem_composta_usa_numero_logico_e_total_logico() {
    let w = mock_world(
        "#set page(numbering: \"1 / 1\")\n#counter(page).update(10)\nOne\n#pagebreak()\nTwo\n#pagebreak()\nThree",
    );
    let mut timings = Timings::default();
    let doc = compile_to_paged_document_full_error(&w, &w.source, false, &mut timings)
        .0
        .expect("numeração composta deve compilar");
    assert_eq!(
        doc.pages
            .iter()
            .map(|page| frame_items_text(&page.foreground))
            .collect::<Vec<_>>(),
        ["10 / 12", "11 / 12", "12 / 12"],
    );
}

#[test]
fn p1486_callback_de_numbering_usa_fallback_fisico_quando_filtrado() {
    use typst_core::entities::document_format_options::PageRange;
    let w = mock_world(
        "#set page(numbering: (current, total) => [L#current])\nOne\n#pagebreak()\nTwo\n#pagebreak()\nThree",
    );
    let mut timings = Timings::default();
    let doc = compile_to_paged_document_full_error(&w, &w.source, false, &mut timings)
        .0
        .expect("callback deve compilar");
    let ranges = PageRanges::new(
        [1, 3]
            .into_iter()
            .map(|index| PageRange::at(std::num::NonZeroUsize::new(index).unwrap()))
            .collect(),
    );
    let pdf =
        export_pdf_with_document_id_and_tags_and_serialization_and_pages_and_standard(
            &doc,
            None,
            StreamMode::Verbose,
            PdfTags::Disabled,
            PdfSerializationMode::Compact,
            Some(ranges),
            PdfStandards::default(),
        );
    let raw = String::from_utf8_lossy(&pdf);
    assert!(raw.contains("/St 1") && raw.contains("/St 3"), "{raw}");
    assert!(!raw.contains("/St 2"), "página excluída não deve receber label");
}

#[test]
fn p1486_bundle_preserva_offset_apos_html_svg_png() {
    use typst_core::entities::compiler_features::{Feature, Features};

    let mut features = Features::empty();
    features.enable(Feature::Bundle);
    features.enable(Feature::Html);
    let run = |source: &str| {
        let world = mock_world(source);
        compile_to_bundle_files(
            &world,
            &world.source,
            BundleCompileOptions {
                full_error: false,
                features,
                document_id: None,
                pdf_stream_mode: StreamMode::Verbose,
                pdf_serialization: PdfSerializationMode::Compact,
                pdf_tagged_override: None,
                pdf_pages_override: None,
                pdf_standard_override: None,
                png_ppi_override: None,
                html_serialization: crate::export::HtmlSerializationMode::Crystalline,
                pretty_override: None,
            },
        )
        .0
        .expect("bundle P1486 deve compilar")
    };
    for bridge in [
        "#document(\"bridge.html\")[Bridge]",
        "#document(\"bridge.svg\")[Bridge]\n#document(\"bridge.png\")[Bridge]",
    ] {
        let source = format!(
            "#document(\"first.pdf\")[#set page(numbering: \"1\")\n\
             #counter(page).update(10) First #pagebreak() Second]\n\
             {bridge}\n\
             #document(\"last.pdf\")[#set page(numbering: \"1\")\n\
             #set format.pdf(pages: (1, 3), tagged: false)\n\
             #counter(page).update(20) Third #pagebreak() Fourth #pagebreak() Fifth]"
        );
        let files = run(&source);
        let first = files.iter().find(|file| file.path == "first.pdf").unwrap();
        let last = files.iter().find(|file| file.path == "last.pdf").unwrap();
        let first_pdf = String::from_utf8_lossy(&first.data);
        let last_pdf = String::from_utf8_lossy(&last.data);
        assert!(
            first_pdf.contains("/St 10") && first_pdf.contains("/St 11"),
            "{bridge}: primeira numeração"
        );
        assert!(last_pdf.contains("/Count 2"), "{bridge}: seleção da segunda saída");
        assert!(
            last_pdf.contains("/St 20") && last_pdf.contains("/St 22"),
            "{bridge}: offset lógico"
        );
        assert!(!last_pdf.contains("/St 21"), "{bridge}: página excluída não rotulada");
        let first_stream = crate::export::extract_page_content_streams_text(&first.data);
        let last_stream = crate::export::extract_page_content_streams_text(&last.data);
        assert!(
            first_stream.contains("(10) Tj") && first_stream.contains("(11) Tj"),
            "{bridge}: margem do primeiro PDF: {first_stream}"
        );
        assert!(
            last_stream.contains("(20) Tj") && last_stream.contains("(22) Tj"),
            "{bridge}: margem do segundo PDF: {last_stream}"
        );
        assert!(
            !last_stream.contains("(21) Tj"),
            "{bridge}: página excluída não deve ser desenhada: {last_stream}"
        );
    }
}

#[test]
fn p1486_bundle_margem_callback_usa_vista_local_realizada() {
    use typst_core::entities::compiler_features::{Feature, Features};

    let mut features = Features::empty();
    features.enable(Feature::Bundle);
    let world = mock_world(
        "#document(\"first.pdf\")[#set page(numbering: (current, total) => [V#current])\n\
         #counter(page).update(10) First #pagebreak() Second]\n\
         #document(\"last.pdf\")[#set page(numbering: (current, total) => [V#current])\n\
         #counter(page).update(20) Third #pagebreak() Fourth]",
    );
    let files = compile_to_bundle_files(
        &world,
        &world.source,
        BundleCompileOptions {
            full_error: false,
            features,
            document_id: None,
            pdf_stream_mode: StreamMode::Verbose,
            pdf_serialization: PdfSerializationMode::Compact,
            pdf_tagged_override: None,
            pdf_pages_override: None,
            pdf_standard_override: None,
            png_ppi_override: None,
            html_serialization: crate::export::HtmlSerializationMode::Crystalline,
            pretty_override: None,
        },
    )
    .0
    .expect("bundle com callback deve compilar");
    let last = files.iter().find(|file| file.path == "last.pdf").unwrap();
    let stream = crate::export::extract_page_content_streams_text(&last.data);
    assert!(stream.contains("(20) Tj") && stream.contains("(21) Tj"), "{stream}");
}

#[test]
fn p1159_location_page_numbering_ve_func_no_relayout() {
    let w = mock_world(
        "#set page(numbering: (current, total) => [V#current/#total])\n#context repr(here().page-numbering())",
    );
    let source = w.source.clone();
    let mut timings = Timings::default();
    let (result, _) =
        compile_to_paged_document_full_error(&w, &source, false, &mut timings);
    let doc = result.expect("page-numbering contextual deve compilar");
    assert!(
        matches!(
            &doc.pages[0].numbering,
            Some(typst_core::entities::numbering::Numbering::Func(_))
        ),
        "a página deve preservar o callback de numbering: {:?}",
        doc.pages[0].numbering
    );
    let text = doc.pages[0].plain_text();
    assert!(text.contains("=>"), "repr contextual inesperada: {text:?}");
}

#[test]
fn p1159_callback_usa_counter_logico_de_pagina() {
    let w = mock_world(
        "#counter(page).update(7)\n#set page(numbering: (current, total) => [N#current/#total])\nA#pagebreak()B#pagebreak()C",
    );
    let source = w.source.clone();
    let mut timings = Timings::default();
    let (result, _) =
        compile_to_paged_document_full_error(&w, &source, false, &mut timings);
    let doc = result.expect("counter(page) lógico deve compilar");
    let margins = doc
        .pages
        .iter()
        .map(|page| frame_items_text(&page.foreground))
        .collect::<Vec<_>>();
    assert_eq!(margins, ["N7/9", "N8/9", "N9/9"]);
}

#[test]
fn p1159_referencia_usa_vista_unaria_com_footer_explicito() {
    let w = mock_world(
        "#counter(page).update(7)\n#set page(numbering: (..nums) => [R#nums.pos().first()], footer: [EXPL])\n= Alvo <alvo>\n#pagebreak()\n#ref(<alvo>, form: \"page\")",
    );
    let source = w.source.clone();
    let mut timings = Timings::default();
    let (result, _) =
        compile_to_paged_document_full_error(&w, &source, false, &mut timings);
    let doc = result.expect("referência funcional deve compilar");
    assert!(doc.pages.iter().any(|page| page.plain_text().contains("R7")));
    assert!(doc.pages.iter().all(|page| {
        !page.foreground.iter().any(|item| match item {
            FrameItem::Text { text, .. } | FrameItem::TextShaped { text, .. } => {
                text.starts_with('R')
            }
            _ => false,
        })
    }));
}

#[test]
fn p1160_aridade_visivel_preserva_erros_do_callback() {
    for (source_text, expected) in [
        ("#set page(numbering: x => [#x])\nX", "UnexpectedArgument"),
        ("#set page(numbering: (a, b, c) => [#a/#b/#c])\nX", "MissingArgument(c)"),
    ] {
        let w = mock_world(source_text);
        let source = w.source.clone();
        let mut timings = Timings::default();
        let (result, _) =
            compile_to_paged_document_full_error(&w, &source, false, &mut timings);
        let errors = result.expect_err("aridade inválida deve falhar");
        assert!(errors.iter().any(|error| error.described().contains(expected)));
    }
}

#[test]
fn p1160_referencia_binaria_falha_sem_total() {
    let w = mock_world(
        "#set page(numbering: (current, total) => [#current/#total])\n= A <a>\n#pagebreak()\n#ref(<a>, form: \"page\")",
    );
    let source = w.source.clone();
    let mut timings = Timings::default();
    let (result, _) =
        compile_to_paged_document_full_error(&w, &source, false, &mut timings);
    let errors = result.expect_err("referência passa somente current");
    assert!(errors
        .iter()
        .any(|error| error.described().contains("MissingArgument(total)")));
}

#[test]
fn p1160_retorno_int_e_none_preservam_morfologia() {
    let w = mock_world(
        "#set page(numbering: (current, total) => 42)\nA\n#pagebreak()\n#set page(numbering: (current, total) => none)\nB",
    );
    let source = w.source.clone();
    let mut timings = Timings::default();
    let (result, _) =
        compile_to_paged_document_full_error(&w, &source, false, &mut timings);
    let doc = result.expect("retornos heterogéneos devem compilar");
    let margins = doc
        .pages
        .iter()
        .map(|page| frame_items_text(&page.foreground))
        .collect::<Vec<_>>();
    assert_eq!(margins, ["42", ""]);
}

#[test]
fn p1160_page_run_restaura_numbering_externo() {
    let w = mock_world(
        "#set page(numbering: \"I\")\n#page(numbering: (current, total) => [X#current/#total])[A#pagebreak()B]\n#pagebreak()\nC",
    );
    let source = w.source.clone();
    let mut timings = Timings::default();
    let (result, _) =
        compile_to_paged_document_full_error(&w, &source, false, &mut timings);
    let doc = result.expect("page-run funcional deve compilar");
    let margins = doc
        .pages
        .iter()
        .map(|page| frame_items_text(&page.foreground))
        .collect::<Vec<_>>();
    assert_eq!(margins, ["X1/3", "X2/3", "III"]);
}

#[test]
fn p1160_callback_preserva_markup_forte() {
    let w = mock_world("#set page(numbering: (a, b) => [*B*])\nX");
    let source = w.source.clone();
    let mut timings = Timings::default();
    let (result, _) =
        compile_to_paged_document_full_error(&w, &source, false, &mut timings);
    let doc = result.expect("markup forte deve compilar");
    assert!(contains_bold_text(&doc.pages[0].foreground, "B"));
}

// ── Passo 140B: dispatch font-aware ───────────────────────────────

use ecow::EcoString;
use typst_core::entities::font_book::{
    Coverage, FontFlags, FontInfo, FontStretch, FontStyle, FontWeight,
};
use typst_core::entities::font_list::{FontFamily, FontList};
use typst_core::entities::layout_types::{
    FrameItem, PagedDocument, Point, Pt, TextStyle,
};

fn text_item_with_font(font: Option<FontList>) -> FrameItem {
    let mut style = TextStyle::regular(Pt(12.0));
    style.font = font;
    FrameItem::Text {
        pos: Point::ZERO,
        text: "X".into(),
        style,
        bidi: None,
    }
}

fn page_with(items: Vec<FrameItem>) -> Page {
    Page {
        width: 100.0,
        height: 100.0,
        numbering: None,
        logical_number: 1,
        supplement: typst_core::entities::content::Content::Empty,
        bleed: Default::default(),
        fill: Default::default(),
        background: vec![],
        foreground: vec![],
        items,
    }
}

fn font_list(name: &str) -> FontList {
    FontList::single(EcoString::from(name))
}

// ── resolve_font ──────────────────────────────────────────────────

/// MockWorld com `FontBook` e bytes de font injectados por índice.
struct FontMockWorld {
    library: Library,
    book: FontBook,
    fonts: Vec<Option<Font>>,
}
impl World for FontMockWorld {
    fn library(&self) -> &Library {
        &self.library
    }
    fn book(&self) -> &FontBook {
        &self.book
    }
    fn main(&self) -> FileId {
        FileId::from_raw(NonZeroU16::new(1).unwrap())
    }
    fn source(&self, _: FileId) -> FileResult<Source> {
        Err(FileError::NotFound(Default::default()))
    }
    fn file(&self, _: FileId) -> FileResult<Bytes> {
        Err(FileError::NotFound(Default::default()))
    }
    fn font(&self, i: usize) -> Option<Font> {
        self.fonts.get(i).cloned().flatten()
    }
    fn today(
        &self,
        _: Option<typst_core::entities::duration::Duration>,
    ) -> Option<Datetime> {
        None
    }
}

fn font_info(family: &str) -> FontInfo {
    FontInfo {
        family: family.into(),
        variant: FontVariant {
            style: FontStyle::Normal,
            weight: FontWeight::REGULAR,
            stretch: FontStretch::NORMAL,
        },
        flags: FontFlags::default(),
        coverage: Coverage::default(),
    }
}

#[test]
fn resolve_font_match_primeiro_devolve_bytes() {
    let mut book = FontBook::new();
    book.push(font_info("Inria Serif"));
    let bytes_esperados = vec![0x11, 0x22, 0x33];
    let world = FontMockWorld {
        library: Library::new(),
        book,
        fonts: vec![Some(Font::from_data(bytes_esperados.clone()))],
    };
    let fl = font_list("Inria Serif");
    let got = resolve_font(&fl, &FontVariant::default(), &world).expect("deve resolver");
    assert_eq!(got, bytes_esperados);
}

#[test]
fn resolve_font_nao_match_devolve_none() {
    let mut book = FontBook::new();
    book.push(font_info("Outra"));
    let world = FontMockWorld {
        library: Library::new(),
        book,
        fonts: vec![Some(Font::from_data(vec![0]))],
    };
    let fl = font_list("Não Existe");
    assert!(resolve_font(&fl, &FontVariant::default(), &world).is_none());
}

#[test]
fn resolve_font_font_book_vazio_devolve_none() {
    let world = FontMockWorld {
        library: Library::new(),
        book: FontBook::new(),
        fonts: vec![],
    };
    let fl = font_list("Qualquer");
    assert!(resolve_font(&fl, &FontVariant::default(), &world).is_none());
}

// ── Passo 141: array fallback chain ───────────────────────────────

fn font_list_multi(names: &[&str]) -> FontList {
    let families = names.iter().map(|n| FontFamily::new(EcoString::from(*n))).collect();
    FontList::new(families).expect("lista não-vazia")
}

#[test]
fn resolve_font_lista_match_indice_0() {
    let mut book = FontBook::new();
    book.push(font_info("A"));
    let bytes_a = vec![0xAA, 0xAA];
    let world = FontMockWorld {
        library: Library::new(),
        book,
        fonts: vec![Some(Font::from_data(bytes_a.clone()))],
    };
    let fl = font_list_multi(&["A", "B", "C"]);
    let got = resolve_font(&fl, &FontVariant::default(), &world).expect("deve resolver");
    assert_eq!(got, bytes_a, "primeira família vence quando existe");
}

#[test]
fn resolve_font_lista_match_indice_1() {
    // FontBook só tem "B"; "X" não resolve, "B" sim.
    let mut book = FontBook::new();
    book.push(font_info("B"));
    let bytes_b = vec![0xBB, 0xBB];
    let world = FontMockWorld {
        library: Library::new(),
        book,
        fonts: vec![Some(Font::from_data(bytes_b.clone()))],
    };
    let fl = font_list_multi(&["X", "B", "C"]);
    let got =
        resolve_font(&fl, &FontVariant::default(), &world).expect("deve resolver via B");
    assert_eq!(got, bytes_b, "segunda família vence quando primeira falha");
}

#[test]
fn resolve_font_lista_match_indice_2() {
    // FontBook só tem "C"; "X" e "Y" não resolvem.
    let mut book = FontBook::new();
    book.push(font_info("C"));
    let bytes_c = vec![0xCC, 0xCC];
    let world = FontMockWorld {
        library: Library::new(),
        book,
        fonts: vec![Some(Font::from_data(bytes_c.clone()))],
    };
    let fl = font_list_multi(&["X", "Y", "C"]);
    let got =
        resolve_font(&fl, &FontVariant::default(), &world).expect("deve resolver via C");
    assert_eq!(got, bytes_c, "terceira família vence quando duas primeiras falham");
}

#[test]
fn resolve_font_lista_sem_match_devolve_none() {
    // FontBook só tem "Outra"; nenhuma família da lista resolve.
    let mut book = FontBook::new();
    book.push(font_info("Outra"));
    let world = FontMockWorld {
        library: Library::new(),
        book,
        fonts: vec![Some(Font::from_data(vec![0xFF]))],
    };
    let fl = font_list_multi(&["X", "Y", "Z"]);
    assert!(
        resolve_font(&fl, &FontVariant::default(), &world).is_none(),
        "nenhuma família resolve → fallback Helvetica via None"
    );
}

// ── Passo 146: multi-font per document ────────────────────────────

#[test]
fn collect_fonts_from_doc_documento_vazio_devolve_vazio() {
    let doc = PagedDocument::new(vec![]);
    let world = mock_world("");
    assert!(collect_fonts_from_doc(&doc, &world).is_empty());
}

#[test]
fn collect_fonts_from_doc_uma_font_devolve_unitario() {
    let doc = PagedDocument::new(vec![page_with(vec![text_item_with_font(Some(
        font_list("Inria"),
    ))])]);
    let world = mock_world("");
    let collected = collect_fonts_from_doc(&doc, &world);
    assert_eq!(collected.len(), 1);
    assert_eq!(collected[0].0.as_slice()[0].name.as_str(), Some("inria"));
}

#[test]
fn collect_fonts_from_doc_duas_distintas_devolve_par_em_ordem() {
    let doc = PagedDocument::new(vec![page_with(vec![
        text_item_with_font(Some(font_list("Primeira"))),
        text_item_with_font(Some(font_list("Segunda"))),
    ])]);
    let world = mock_world("");
    let collected = collect_fonts_from_doc(&doc, &world);
    assert_eq!(collected.len(), 2);
    assert_eq!(collected[0].0.as_slice()[0].name.as_str(), Some("primeira"));
    assert_eq!(collected[1].0.as_slice()[0].name.as_str(), Some("segunda"));
}

#[test]
fn collect_fonts_from_doc_duas_iguais_dispersas_dedup() {
    // "A" e "B" intercalados em duas páginas: dedup deve produzir
    // [A, B] em ordem de primeira ocorrência.
    let doc = PagedDocument::new(vec![
        page_with(vec![
            text_item_with_font(Some(font_list("A"))),
            text_item_with_font(Some(font_list("B"))),
        ]),
        page_with(vec![
            text_item_with_font(Some(font_list("A"))),
            text_item_with_font(Some(font_list("B"))),
        ]),
    ]);
    let world = mock_world("");
    let collected = collect_fonts_from_doc(&doc, &world);
    assert_eq!(
        collected.len(),
        2,
        "dedup estrutural: A e B aparecem cada um uma vez no resultado"
    );
    assert_eq!(collected[0].0.as_slice()[0].name.as_str(), Some("a"));
    assert_eq!(collected[1].0.as_slice()[0].name.as_str(), Some("b"));
}

// resolve_fonts (plural)

#[test]
fn resolve_fonts_todos_resolvem() {
    let mut book = FontBook::new();
    book.push(font_info("A"));
    book.push(font_info("B"));
    let world = FontMockWorld {
        library: Library::new(),
        book,
        fonts: vec![Some(Font::from_data(vec![0xAA])), Some(Font::from_data(vec![0xBB]))],
    };
    let inputs = vec![
        (font_list("A"), FontVariant::default(), FontVariations::default()),
        (font_list("B"), FontVariant::default(), FontVariations::default()),
    ];
    let out = resolve_fonts(&inputs, &world);
    assert_eq!(out.len(), 2);
    assert_eq!(out[0].1, vec![0xAA]);
    assert_eq!(out[1].1, vec![0xBB]);
}

#[test]
fn resolve_fonts_alguns_nao_resolvem_filtrados() {
    // FontBook só tem "A"; "B" não resolve → filtrado silenciosamente.
    let mut book = FontBook::new();
    book.push(font_info("A"));
    let world = FontMockWorld {
        library: Library::new(),
        book,
        fonts: vec![Some(Font::from_data(vec![0xAA]))],
    };
    let inputs = vec![
        (font_list("A"), FontVariant::default(), FontVariations::default()),
        (font_list("B"), FontVariant::default(), FontVariations::default()),
    ];
    let out = resolve_fonts(&inputs, &world);
    assert_eq!(out.len(), 1, "B silenciosamente filtrado");
    assert_eq!(out[0].1, vec![0xAA]);
}

#[test]
fn resolve_fonts_nenhum_resolve_devolve_vazio() {
    let mut book = FontBook::new();
    book.push(font_info("Outra"));
    let world = FontMockWorld {
        library: Library::new(),
        book,
        fonts: vec![Some(Font::from_data(vec![0]))],
    };
    let inputs = vec![
        (font_list("X"), FontVariant::default(), FontVariations::default()),
        (font_list("Y"), FontVariant::default(), FontVariations::default()),
    ];
    assert!(resolve_fonts(&inputs, &world).is_empty());
}

// ── Passo 407: regex keys em FontList (DEBT-52) ─────────────────────

use typst_core::entities::regex::Regex;

fn font_list_regex(pattern: &str) -> FontList {
    FontList::new(vec![FontFamily::new_regex(Regex::new(pattern).unwrap(), vec![])])
        .expect("lista não-vazia")
}

#[test]
fn resolve_font_regex_key_match() {
    let mut book = FontBook::new();
    book.push(font_info("Name Bold"));
    let bytes = vec![0xDD, 0xDD];
    let world = FontMockWorld {
        library: Library::new(),
        book,
        fonts: vec![Some(Font::from_data(bytes.clone()))],
    };
    let fl = font_list_regex("Name.*");
    let got = resolve_font(&fl, &FontVariant::default(), &world)
        .expect("deve resolver via regex");
    assert_eq!(got, bytes);
}

#[test]
fn resolve_font_regex_key_no_match() {
    let mut book = FontBook::new();
    book.push(font_info("Other"));
    let world = FontMockWorld {
        library: Library::new(),
        book,
        fonts: vec![Some(Font::from_data(vec![0xEE]))],
    };
    let fl = font_list_regex("Name.*");
    assert!(resolve_font(&fl, &FontVariant::default(), &world).is_none());
}

#[test]
fn resolve_font_literal_still_works_after_p407() {
    let mut book = FontBook::new();
    book.push(font_info("Inria Serif"));
    let bytes = vec![0x11, 0x22];
    let world = FontMockWorld {
        library: Library::new(),
        book,
        fonts: vec![Some(Font::from_data(bytes.clone()))],
    };
    let fl = font_list("Inria Serif");
    let got = resolve_font(&fl, &FontVariant::default(), &world)
        .expect("literal continua a resolver");
    assert_eq!(got, bytes);
}

// ── P1467 (RED — Agente B) — resolução documental/CLI de
// `format.pdf.tagged`/`format.pdf.pretty` ao nível de integração de
// pipeline. A entry point pública sugerida pelo L0
// (`infra/pipeline.md` §P1467 "API e resolução") ainda não existe
// neste baseline — a suite inteira falha por erro de compilação até
// `compile_to_pdf_bytes_full_error_and_document_id_with_features_and_tagged_and_pretty_override`
// ser materializada (Agente A, em paralelo).

fn has_tagged_pdf_morphology(pdf: &[u8]) -> bool {
    let raw = String::from_utf8_lossy(pdf);
    raw.contains("/StructTreeRoot") && raw.contains("/MarkInfo")
}

fn newline_count(pdf: &[u8]) -> usize {
    pdf.iter().filter(|&&byte| byte == b'\n').count()
}

fn compile_pdf_with_overrides(
    source_text: &str,
    pdf_tagged_override: Option<bool>,
    pretty_override: Option<bool>,
) -> Vec<u8> {
    let world = mock_world(source_text);
    let (result, _warnings) =
        compile_to_pdf_bytes_full_error_and_document_id_with_features_and_tagged_and_pretty_override(
            &world,
            &world.source,
            false,
            None,
            StreamMode::Verbose,
            pdf_tagged_override,
            typst_core::entities::compiler_features::Features::default(),
            pretty_override,
        );
    result.expect("compilação PDF P1467 deve ter sucesso")
}

#[test]
fn p1467_pipeline_absence_of_both_resolves_document_auto_to_tagged() {
    let pdf = compile_pdf_with_overrides("Hello", None, None);
    assert!(
        has_tagged_pdf_morphology(&pdf),
        "auto sem seleção de páginas deve resolver para tagueado"
    );
}

#[test]
fn p1467_pipeline_document_tagged_false_untags_without_override() {
    let pdf =
        compile_pdf_with_overrides("#set format.pdf(tagged: false)\nHello", None, None);
    assert!(!has_tagged_pdf_morphology(&pdf));
}

#[test]
fn p1467_pipeline_document_tagged_true_is_explicit_and_tags() {
    let pdf =
        compile_pdf_with_overrides("#set format.pdf(tagged: true)\nHello", None, None);
    assert!(has_tagged_pdf_morphology(&pdf));
}

#[test]
fn p1467_pipeline_override_false_wins_over_document_tagged_true() {
    let pdf = compile_pdf_with_overrides(
        "#set format.pdf(tagged: true)\nHello",
        Some(false),
        None,
    );
    assert!(!has_tagged_pdf_morphology(&pdf));
}

#[test]
fn p1467_pipeline_override_true_wins_over_document_tagged_false() {
    let pdf = compile_pdf_with_overrides(
        "#set format.pdf(tagged: false)\nHello",
        Some(true),
        None,
    );
    assert!(has_tagged_pdf_morphology(&pdf));
}

#[test]
fn p1467_pipeline_pretty_override_wins_over_document_pretty_false() {
    let compact =
        compile_pdf_with_overrides("#set format.pdf(pretty: false)\nHello", None, None);
    let pretty = compile_pdf_with_overrides(
        "#set format.pdf(pretty: false)\nHello",
        None,
        Some(true),
    );
    assert!(
        newline_count(&pretty) > newline_count(&compact),
        "--pretty deve vencer o documento e produzir mais newlines estruturais"
    );
}

#[test]
fn p1467_pipeline_pretty_override_false_wins_over_document_pretty_true() {
    let baseline = compile_pdf_with_overrides("Hello", None, None);
    let overridden = compile_pdf_with_overrides(
        "#set format.pdf(pretty: true)\nHello",
        None,
        Some(false),
    );
    assert_eq!(
        newline_count(&overridden),
        newline_count(&baseline),
        "override explícito false deve produzir a mesma forma compacta do baseline"
    );
}

#[test]
fn p1467_pipeline_document_pretty_true_without_override() {
    let compact = compile_pdf_with_overrides("Hello", None, None);
    let pretty =
        compile_pdf_with_overrides("#set format.pdf(pretty: true)\nHello", None, None);
    assert!(newline_count(&pretty) > newline_count(&compact));
}

#[test]
fn p1467_pipeline_absence_of_both_flags_is_compact_by_default() {
    let baseline = compile_pdf_with_overrides("Hello", None, None);
    let explicit_false =
        compile_pdf_with_overrides("#set format.pdf(pretty: false)\nHello", None, None);
    assert_eq!(newline_count(&baseline), newline_count(&explicit_false));
}

#[test]
fn p1467_pipeline_tagged_and_pretty_combine_independently() {
    let untagged_pretty = compile_pdf_with_overrides(
        "#set format.pdf(tagged: false)\n#set format.pdf(pretty: true)\nHello",
        None,
        None,
    );
    let untagged_compact =
        compile_pdf_with_overrides("#set format.pdf(tagged: false)\nHello", None, None);

    assert!(!has_tagged_pdf_morphology(&untagged_pretty));
    assert!(!has_tagged_pdf_morphology(&untagged_compact));
    assert!(newline_count(&untagged_pretty) > newline_count(&untagged_compact));
}

#[test]
fn p1467_svg_output_is_neutral_to_pdf_format_options() {
    let world_without = mock_world("#rect(width: 10pt, height: 10pt)");
    let (without, _, _) =
        compile_to_svg_string_with_timings_full_error_and_features_and_pretty_override(
            &world_without,
            &world_without.source,
            false,
            typst_core::entities::compiler_features::Features::default(),
            None,
        );

    let world_with_pdf = mock_world(
        "#set format.pdf(tagged: false, pretty: true)\n#rect(width: 10pt, height: 10pt)",
    );
    let (with_pdf_options, _, _) =
        compile_to_svg_string_with_timings_full_error_and_features_and_pretty_override(
            &world_with_pdf,
            &world_with_pdf.source,
            false,
            typst_core::entities::compiler_features::Features::default(),
            None,
        );

    assert_eq!(
        without.expect("SVG sem opções PDF deve compilar"),
        with_pdf_options.expect("SVG com #set format.pdf deve compilar e ser idêntico"),
        "P1467: format.pdf não pode influenciar o export SVG"
    );
}

// ── P1468 (RED — Agente B) — resolução de `format.pdf.pages` e
// interação com `tagged`. `resolve_pdf_pages_and_tags` (contrato de
// `infra/pipeline.md` §P1468) ainda não existe neste baseline (só
// `resolve_pdf_tags`, P1467); a nova entry point pública
// `..._tagged_and_pretty_and_pages_override` também não existe. A
// suite inteira falha por erro de compilação até ambas serem
// materializadas (Agente A, em paralelo).
use typst_core::entities::document_format_options::{PageRange, PageRanges};

fn single_page(n: usize) -> PageRanges {
    let p = std::num::NonZeroUsize::new(n).unwrap();
    PageRanges::new(vec![PageRange { start: Some(p), end: Some(p) }])
}

#[test]
fn p1468_resolve_pages_absent_matches_p1467_tagged_resolution() {
    let auto = DocumentFormatOptions::default();
    let (pages, tags, diagnostics) = resolve_pdf_pages_and_tags(None, None, &auto)
        .expect("sem pages, sem erro (comportamento P1467)");
    assert_eq!(pages, None);
    assert_eq!(tags, PdfTags::Enabled, "auto sem pages continua tagueado (P1467)");
    assert!(diagnostics.is_empty());

    let mut tagged_false = DocumentFormatOptions::default();
    tagged_false.pdf.tagged = PdfTagged::Explicit(false);
    let (pages, tags, diagnostics) =
        resolve_pdf_pages_and_tags(None, None, &tagged_false)
            .expect("sem pages, sem erro (comportamento P1467)");
    assert_eq!(pages, None);
    assert_eq!(tags, PdfTags::Disabled);
    assert!(diagnostics.is_empty());
}

#[test]
fn p1468_resolve_pages_present_with_document_tagged_explicit_true_errors() {
    let mut options = DocumentFormatOptions::default();
    options.pdf.tagged = PdfTagged::Explicit(true);
    let errors = resolve_pdf_pages_and_tags(Some(single_page(1)), None, &options)
        .expect_err("documento pede tagged:true + pages deve falhar");
    assert!(
        errors
            .iter()
            .any(|e| e.described().contains("CannotEnableTaggedPdfWithPageRange")),
        "{errors:?}"
    );
}

#[test]
fn p1468_resolve_pages_present_with_auto_tagged_warns_and_disables() {
    let options = DocumentFormatOptions::default(); // tagged == Auto
    let (pages, tags, diagnostics) =
        resolve_pdf_pages_and_tags(Some(single_page(1)), None, &options)
            .expect("auto + pages não deve ser erro, só warning");
    assert_eq!(pages, Some(single_page(1)));
    assert_eq!(tags, PdfTags::Disabled);
    assert!(
        diagnostics
            .iter()
            .any(|d| d.described().contains("PageRangeDisablesPdfTagging")),
        "{diagnostics:?}"
    );
    let hints: Vec<_> = diagnostics
        .iter()
        .flat_map(|d| d.described_hints().into_iter())
        .collect();
    assert!(hints.iter().any(|h| h.contains("ResultingPdfInaccessible")), "{hints:?}");
    assert!(hints.iter().any(|h| h.contains("SetPdfTaggedFalseToSilence")), "{hints:?}");
}

#[test]
fn p1468_resolve_pages_present_with_document_tagged_explicit_false_is_silent() {
    let mut options = DocumentFormatOptions::default();
    options.pdf.tagged = PdfTagged::Explicit(false);
    let (pages, tags, diagnostics) =
        resolve_pdf_pages_and_tags(Some(single_page(1)), None, &options)
            .expect("tagged:false + pages não deve falhar");
    assert_eq!(pages, Some(single_page(1)));
    assert_eq!(tags, PdfTags::Disabled);
    assert!(diagnostics.is_empty(), "{diagnostics:?}");
}

#[test]
fn p1468_resolve_pages_cli_override_wins_over_document_pages() {
    let mut options = DocumentFormatOptions::default();
    options.pdf.tagged = PdfTagged::Explicit(false);
    options.pdf.pages = Some(single_page(5));
    let (pages, _tags, _diagnostics) =
        resolve_pdf_pages_and_tags(Some(single_page(1)), None, &options)
            .expect("override deve vencer, sem erro");
    assert_eq!(
        pages,
        Some(single_page(1)),
        "override CLI de pages deve vencer o documento"
    );
}

#[test]
fn p1468_resolve_pages_falls_back_to_document_then_none() {
    let mut with_document_pages = DocumentFormatOptions::default();
    with_document_pages.pdf.tagged = PdfTagged::Explicit(false);
    with_document_pages.pdf.pages = Some(single_page(3));
    let (pages, _, _) = resolve_pdf_pages_and_tags(None, None, &with_document_pages)
        .expect("documento define pages, sem override");
    assert_eq!(pages, Some(single_page(3)));

    let neither = DocumentFormatOptions::default();
    let (pages, _, _) =
        resolve_pdf_pages_and_tags(None, None, &neither).expect("nenhum define pages");
    assert_eq!(pages, None);
}

#[test]
fn p1468_resolve_pages_tagged_override_still_applies_when_pages_absent() {
    // Regressão P1467: `tagged_override` continua a funcionar quando
    // `pages` não está presente (comportamento idêntico a
    // `resolve_pdf_tags`).
    let options = DocumentFormatOptions::default();
    let (pages, tags, diagnostics) =
        resolve_pdf_pages_and_tags(None, Some(false), &options)
            .expect("override tagged sem pages não deve falhar");
    assert_eq!(pages, None);
    assert_eq!(tags, PdfTags::Disabled);
    assert!(diagnostics.is_empty());
}

#[test]
fn p1468_pipeline_new_entry_point_with_none_pages_matches_old_entry_point() {
    let world = mock_world("#set format.pdf(pretty: true)\nHello");
    let (old_result, _old_warnings) =
        compile_to_pdf_bytes_full_error_and_document_id_with_features_and_tagged_and_pretty_override(
            &world,
            &world.source,
            false,
            None,
            StreamMode::Verbose,
            None,
            typst_core::entities::compiler_features::Features::default(),
            None,
        );
    let (new_result, _new_warnings) =
        compile_to_pdf_bytes_full_error_and_document_id_with_features_and_tagged_and_pretty_and_pages_override(
            &world,
            &world.source,
            false,
            None,
            StreamMode::Verbose,
            None,
            typst_core::entities::compiler_features::Features::default(),
            None,
            None,
        );
    assert_eq!(
        old_result.expect("compilação antiga deve suceder"),
        new_result.expect("compilação nova deve suceder"),
        "P1468: entry point antiga (P1467) deve continuar byte-idêntica quando pages=None"
    );
}

#[test]
fn p1468_pipeline_pages_override_without_document_tagged_decision_disables_tags_with_warning(
) {
    let world = mock_world("Hello\n#pagebreak()\nWorld");
    let (result, warnings) =
        compile_to_pdf_bytes_full_error_and_document_id_with_features_and_tagged_and_pretty_and_pages_override(
            &world,
            &world.source,
            false,
            None,
            StreamMode::Verbose,
            None,
            typst_core::entities::compiler_features::Features::default(),
            None,
            Some(single_page(1)),
        );
    let pdf = result.expect("pages sem tagged explícito não deve falhar a compilação");
    assert!(
        !has_tagged_pdf_morphology(&pdf),
        "auto + pages deve resolver destagueado (warning, não erro)"
    );
    assert!(
        warnings
            .iter()
            .any(|w| w.described().contains("PageRangeDisablesPdfTagging")),
        "{warnings:?}"
    );
}

#[test]
fn p1468_pipeline_pages_override_with_document_tagged_true_errors_end_to_end() {
    let world = mock_world("#set format.pdf(tagged: true)\nHello");
    let (result, _warnings) =
        compile_to_pdf_bytes_full_error_and_document_id_with_features_and_tagged_and_pretty_and_pages_override(
            &world,
            &world.source,
            false,
            None,
            StreamMode::Verbose,
            None,
            typst_core::entities::compiler_features::Features::default(),
            None,
            Some(single_page(1)),
        );
    let errors = result.expect_err("documento pede tagged:true + pages CLI deve falhar");
    assert!(
        errors
            .iter()
            .any(|e| e.described().contains("CannotEnableTaggedPdfWithPageRange")),
        "{errors:?}"
    );
}

// ── P1469 (RED — Agente B) — resolução de `format.pdf.standard` e
// interação com `tagged`/`pages` (contrato de linguagem, escopo
// reduzido — ver `infra/pipeline.md` P1469 e
// `entities/document_format_options.md` P1469). `PdfStandard`/
// `PdfStandards`/`PdfVersion`/`PdfArchival` (entities) e
// `resolve_pdf_pages_tags_and_standards` ainda não existem neste
// baseline (`65e68ad45dcbfd8db00aeda78d0d2fbaaadefb27`); este módulo
// falha por erro de compilação até o carrier P1469 (mesmo gate
// ADR-0127) ser materializado por outro agente em paralelo.
use typst_core::entities::document_format_options::{
    PdfArchival, PdfStandard, PdfStandards, PdfVersion,
};

fn standards(names: &[PdfStandard]) -> PdfStandards {
    PdfStandards::new(names.iter().copied()).expect("combinação de teste deve ser válida")
}

#[test]
fn p1469_resolve_standard_absent_matches_p1468_pages_and_tags_behavior() {
    // Sem `standard` (nem override, nem documento): comportamento
    // (pages, tags) idêntico a `resolve_pdf_pages_and_tags` (P1468), e
    // `standards_final == PdfStandards::default()` (versão efetiva
    // 1.7, sem archival/accessibility).
    let options = DocumentFormatOptions::default();
    let (pages, tags, standards_final, diagnostics) =
        resolve_pdf_pages_tags_and_standards(None, None, None, &options)
            .expect("sem standard, sem erro");
    assert_eq!(pages, None);
    assert_eq!(tags, PdfTags::Enabled);
    assert_eq!(standards_final, PdfStandards::default());
    assert_eq!(standards_final.version, PdfVersion::V1_7);
    assert!(diagnostics.is_empty());
}

#[test]
fn p1469_resolve_standard_non_accessible_profile_with_tagged_false_has_no_error() {
    let mut options = DocumentFormatOptions::default();
    options.pdf.tagged = PdfTagged::Explicit(false);
    let (_, tags, standards_final, diagnostics) = resolve_pdf_pages_tags_and_standards(
        None,
        None,
        Some(standards(&[PdfStandard::A2b])),
        &options,
    )
    .expect("a-2b (não acessível) + tagged:false não deve falhar");
    assert_eq!(tags, PdfTags::Disabled);
    assert_eq!(standards_final.archival, Some(PdfArchival::A2b));
    assert!(diagnostics.is_empty());
}

#[test]
fn p1469_resolve_standard_accessible_profile_with_document_tagged_explicit_false_errors_without_pages_hint(
) {
    let mut options = DocumentFormatOptions::default();
    options.pdf.tagged = PdfTagged::Explicit(false);
    let errors = resolve_pdf_pages_tags_and_standards(
        None,
        None,
        Some(standards(&[PdfStandard::A1a])),
        &options,
    )
    .expect_err("perfil acessível + tagged:false documental deve falhar");
    assert!(
        errors
            .iter()
            .any(|e| e.described().contains("CannotDisableTaggingForStandard")),
        "{errors:?}"
    );
    let hints: Vec<_> =
        errors.iter().flat_map(|e| e.described_hints().into_iter()).collect();
    assert!(
        hints.is_empty(),
        "sem `pages` ativo, não deve haver hint de pages: {hints:?}"
    );
}

#[test]
fn p1469_resolve_standard_accessible_profile_with_pages_active_errors_with_pages_hint() {
    let options = DocumentFormatOptions::default(); // tagged == Auto
    let errors = resolve_pdf_pages_tags_and_standards(
        Some(single_page(1)),
        None,
        Some(standards(&[PdfStandard::Ua1])),
        &options,
    )
    .expect_err("perfil acessível + pages ativo deve falhar");
    assert!(
        errors
            .iter()
            .any(|e| e.described().contains("CannotDisableTaggingForStandard")),
        "{errors:?}"
    );
    let hints: Vec<_> =
        errors.iter().flat_map(|e| e.described_hints().into_iter()).collect();
    assert!(
        hints.iter().any(|h| h.contains("PagesImplyTaggedFalse")),
        "causa raiz foi `pages`, hint deve aparecer: {hints:?}"
    );
}

#[test]
fn p1469_resolve_standard_accessible_profile_with_tagged_true_or_no_decision_has_no_error(
) {
    // `tagged: true` explícito (documento) + perfil acessível: sem erro.
    let mut explicit_true = DocumentFormatOptions::default();
    explicit_true.pdf.tagged = PdfTagged::Explicit(true);
    let (_, tags, _, diagnostics) = resolve_pdf_pages_tags_and_standards(
        None,
        None,
        Some(standards(&[PdfStandard::A2a])),
        &explicit_true,
    )
    .expect("tagged:true explícito + perfil acessível não deve falhar");
    assert_eq!(tags, PdfTags::Enabled);
    assert!(diagnostics.is_empty());

    // Documento sem decisão (Auto) + perfil acessível + sem `pages`:
    // `tagged` resolve `Enabled` por P1467, sem conflito.
    let no_decision = DocumentFormatOptions::default();
    let (_, tags, _, diagnostics) = resolve_pdf_pages_tags_and_standards(
        None,
        None,
        Some(standards(&[PdfStandard::A2a])),
        &no_decision,
    )
    .expect("auto sem pages + perfil acessível não deve falhar");
    assert_eq!(tags, PdfTags::Enabled);
    assert!(diagnostics.is_empty());
}

#[test]
fn p1469_resolve_standard_precedence_cli_override_wins_over_document() {
    let mut options = DocumentFormatOptions::default();
    options.pdf.standard = Some(standards(&[PdfStandard::A1b]));

    let (_, _, standards_final, _) = resolve_pdf_pages_tags_and_standards(
        None,
        None,
        Some(standards(&[PdfStandard::A4])),
        &options,
    )
    .expect("a-4 sozinho não deve falhar (não acessível)");
    assert_eq!(
        standards_final.archival,
        Some(PdfArchival::A4),
        "override CLI de standard deve vencer o documento"
    );

    // Sem override: cai para o documento.
    let (_, _, standards_final, _) =
        resolve_pdf_pages_tags_and_standards(None, None, None, &options)
            .expect("documento a-1b sozinho não deve falhar");
    assert_eq!(standards_final.archival, Some(PdfArchival::A1b));

    // Nenhum dos dois: cai para o default.
    let neither = DocumentFormatOptions::default();
    let (_, _, standards_final, _) =
        resolve_pdf_pages_tags_and_standards(None, None, None, &neither)
            .expect("nenhum define standard");
    assert_eq!(standards_final, PdfStandards::default());
}

#[test]
fn p1469_resolve_standard_new_function_with_none_standard_matches_old_resolve_pdf_pages_and_tags(
) {
    // Regressão: com `standard_override = None` e documento sem
    // `pdf.standard`, o resultado (pages, tags, diagnostics) deve ser
    // idêntico ao de `resolve_pdf_pages_and_tags` (P1468), e o
    // `PdfStandards` efetivo deve ser o default.
    let options = DocumentFormatOptions::default();
    let (old_pages, old_tags, old_diagnostics) =
        resolve_pdf_pages_and_tags(Some(single_page(2)), None, &options)
            .expect("P1468 não deve falhar");
    let (new_pages, new_tags, standards_final, new_diagnostics) =
        resolve_pdf_pages_tags_and_standards(Some(single_page(2)), None, None, &options)
            .expect("P1469 com standard=None não deve falhar");

    assert_eq!(old_pages, new_pages);
    assert_eq!(old_tags, new_tags);
    assert_eq!(
        old_diagnostics
            .iter()
            .map(|d| d.described().clone())
            .collect::<Vec<_>>(),
        new_diagnostics
            .iter()
            .map(|d| d.described().clone())
            .collect::<Vec<_>>(),
    );
    assert_eq!(standards_final, PdfStandards::default());
}

#[test]
fn p1469_pipeline_new_entry_point_with_none_standard_matches_old_entry_point() {
    // Mesmo padrão de `p1468_pipeline_new_entry_point_with_none_pages_matches_old_entry_point`:
    // a entry point antiga (`..._and_pages_override`, P1468) deve
    // continuar byte-idêntica quando a nova entry point
    // (`..._and_pages_and_standard_override`, P1469) recebe
    // `standard_override = None`.
    let world = mock_world("#set format.pdf(pretty: true)\nHello");
    let (old_result, _old_warnings) =
        compile_to_pdf_bytes_full_error_and_document_id_with_features_and_tagged_and_pretty_and_pages_override(
            &world,
            &world.source,
            false,
            None,
            StreamMode::Verbose,
            None,
            typst_core::entities::compiler_features::Features::default(),
            None,
            None,
        );
    let (new_result, _new_warnings) =
        compile_to_pdf_bytes_full_error_and_document_id_with_features_and_tagged_and_pretty_and_pages_and_standard_override(
            &world,
            &world.source,
            false,
            None,
            StreamMode::Verbose,
            None,
            typst_core::entities::compiler_features::Features::default(),
            None,
            None,
            None,
        );
    assert_eq!(
        old_result.expect("compilação antiga deve suceder"),
        new_result.expect("compilação nova deve suceder"),
        "P1469: entry point antiga (P1468) deve continuar byte-idêntica quando standard=None"
    );
}

fn p1480_compile_with_standard(
    source: &str,
    standard: Option<PdfStandards>,
) -> Result<Vec<u8>, Vec<SourceDiagnostic>> {
    let world = mock_world(source);
    let (result, _warnings) =
        compile_to_pdf_bytes_full_error_and_document_id_with_features_and_tagged_and_pretty_and_pages_and_standard_override(
            &world,
            &world.source,
            false,
            None,
            StreamMode::Verbose,
            None,
            typst_core::entities::compiler_features::Features::default(),
            None,
            None,
            standard,
        );
    result
}

#[test]
fn bundle_ua1_requires_title_before_publishing_pdf() {
    use typst_core::entities::compiler_features::{Feature, Features};

    let run = |body: &str| {
        let source = format!("#document(\"one.pdf\")[{body}]");
        let world = mock_world(&source);
        let mut features = Features::empty();
        features.enable(Feature::Bundle);
        compile_to_bundle_files(
            &world,
            &world.source,
            BundleCompileOptions {
                full_error: false,
                features,
                document_id: None,
                pdf_stream_mode: StreamMode::Verbose,
                pdf_serialization: PdfSerializationMode::Compact,
                pdf_tagged_override: None,
                pdf_pages_override: None,
                pdf_standard_override: None,
                png_ppi_override: None,
                html_serialization: crate::export::HtmlSerializationMode::Crystalline,
                pretty_override: None,
            },
        )
        .0
    };
    let missing = match run("#set format.pdf(standard: \"ua-1\")\nHello") {
        Err(errors) => errors,
        Ok(_) => panic!("PDF/UA-1 sem título deve falhar no bundle"),
    };
    assert_eq!(missing.len(), 1);
    assert_eq!(missing[0].described(), "PdfUa1MissingDocumentTitle");
    assert_eq!(missing[0].described_hints(), vec!["TrySetDocumentTitle"]);

    let titled = {
        let source = "#document(\"one.pdf\", title: [Okay])[#set format.pdf(standard: \"ua-1\")\nHello]";
        let world = mock_world(source);
        let mut features = Features::empty();
        features.enable(Feature::Bundle);
        compile_to_bundle_files(
            &world,
            &world.source,
            BundleCompileOptions {
                full_error: false,
                features,
                document_id: None,
                pdf_stream_mode: StreamMode::Verbose,
                pdf_serialization: PdfSerializationMode::Compact,
                pdf_tagged_override: None,
                pdf_pages_override: None,
                pdf_standard_override: None,
                png_ppi_override: None,
                html_serialization: crate::export::HtmlSerializationMode::Crystalline,
                pretty_override: None,
            },
        )
        .0
        .expect("título válido deve permitir o PDF/UA-1 no bundle")
    };
    assert_eq!(titled.len(), 1);
    assert_eq!(titled[0].path, "one.pdf");
    let titled_pdf = String::from_utf8_lossy(&titled[0].data);
    assert!(titled_pdf.contains("<pdfuaid:part>1</pdfuaid:part>"));
    assert!(titled_pdf.contains("<dc:title>"));

    assert!(run("Hello").is_ok(), "sem UA-1 o título continua opcional");

    let two = concat!(
        "#document(\"first.pdf\", title: [Okay])[#set format.pdf(standard: \"ua-1\")\nFirst]\n",
        "#document(\"second.pdf\")[#set format.pdf(standard: \"ua-1\")\nSecond]",
    );
    let world = mock_world(two);
    let mut features = Features::empty();
    features.enable(Feature::Bundle);
    let (result, _, _) = compile_to_bundle_files(
        &world,
        &world.source,
        BundleCompileOptions {
            full_error: false,
            features,
            document_id: None,
            pdf_stream_mode: StreamMode::Verbose,
            pdf_serialization: PdfSerializationMode::Compact,
            pdf_tagged_override: None,
            pdf_pages_override: None,
            pdf_standard_override: None,
            png_ppi_override: None,
            html_serialization: crate::export::HtmlSerializationMode::Crystalline,
            pretty_override: None,
        },
    );
    let errors = match result {
        Err(errors) => errors,
        Ok(_) => panic!("o segundo documento não pode herdar o primeiro título"),
    };
    assert_eq!(errors[0].described(), "PdfUa1MissingDocumentTitle");
}

#[test]
fn p1480_ua1_sem_titulo_retorna_diagnostico_exato() {
    let errors =
        p1480_compile_with_standard("Hello", Some(standards(&[PdfStandard::Ua1])))
            .expect_err("ua-1 sem document(title:) deve falhar");

    assert_eq!(errors.len(), 1, "esperado um único diagnóstico: {errors:?}");
    assert_eq!(errors[0].described(), "PdfUa1MissingDocumentTitle");
    assert_eq!(errors[0].described_hints(), vec!["TrySetDocumentTitle"]);
}

#[test]
fn p1481_ua1_imagem_real_exige_alt_artifact_nao() {
    use typst_core::entities::elements::pdf_artifact::ArtifactKind;
    use typst_core::entities::layout_types::{SemanticKind, SemanticPlacement};
    let image = FrameItem::Image {
        format: None,
        pos: Point::ZERO,
        data: Arc::new(vec![0xff, 0xd8, 0xff]),
        alt: None,
        width: Pt(10.0),
        height: Pt(10.0),
        intrinsic_width: 1,
        intrinsic_height: 1,
        clip_rect: None,
        orientation: 1,
    };
    let ua1 = standards(&[PdfStandard::Ua1]);
    let mut doc = PagedDocument::new(vec![page_with(vec![image.clone()])]);
    let diag = require_ua1_image_alt(&doc, &ua1).expect("imagem real sem alt");
    assert_eq!(diag.described(), "PdfUa1MissingAltText");
    assert_eq!(diag.described_hints(), vec!["AddAltTextHint"]);
    assert!(require_ua1_image_alt(&doc, &PdfStandards::default()).is_none());
    if let FrameItem::Image { alt, .. } = &mut doc.pages[0].items[0] {
        *alt = Some("".into());
    }
    assert!(require_ua1_image_alt(&doc, &ua1).is_none());
    doc.pages[0].items = vec![FrameItem::Semantic {
        kind: SemanticKind::Artifact(ArtifactKind::Other),
        placement: SemanticPlacement::Inline,
        alt: None,
        items: vec![image],
    }];
    assert!(require_ua1_image_alt(&doc, &ua1).is_none());
}

#[test]
fn p1480_ua1_com_titulo_compila_e_emite_identificacao() {
    let pdf = p1480_compile_with_standard(
        "#set document(title: \"PDF/UA parity audit\")\nHello",
        Some(standards(&[PdfStandard::Ua1])),
    )
    .expect("ua-1 com título deve continuar a compilar");
    let rendered = String::from_utf8_lossy(&pdf);
    assert!(
        rendered.contains("<pdfuaid:part>1</pdfuaid:part>"),
        "pipeline ua-1 deve chegar ao builder com o standard resolvido"
    );
    assert!(
        rendered.contains("/ViewerPreferences << /DisplayDocTitle true >>"),
        "pipeline ua-1 deve emitir a preferência de título"
    );
}

#[test]
fn p1480_sem_ua1_nao_exige_titulo() {
    let default_pdf = p1480_compile_with_standard("Hello", None)
        .expect("sem standard, título deve continuar opcional");
    assert!(
        !String::from_utf8_lossy(&default_pdf).contains("pdfuaid"),
        "sem standard não deve emitir identificação PDF/UA"
    );

    let pdfa_pdf =
        p1480_compile_with_standard("Hello", Some(standards(&[PdfStandard::A2u])))
            .expect("perfil archival isolado não deve exigir título");
    assert!(
        !String::from_utf8_lossy(&pdfa_pdf).contains("pdfuaid"),
        "a-2u isolado não deve emitir identificação PDF/UA"
    );
}

#[test]
fn p1493_html_frame_position_converge_no_pipeline_html() {
    let world = mock_world(concat!(
        "#html.frame(box(width: 100pt, height: 50pt, {\n",
        "  place(top + left, dx: 30pt, dy: 20pt, context {\n",
        "    let loc = here()\n",
        "    assert.eq(loc.page(), none)\n",
        "    assert.eq(loc.position(), (x: 30pt, y: 20pt))\n",
        "  })\n",
        "}))\n",
    ));

    let (result, _warnings) = compile_to_html_string_with_features_and_serialization(
        &world,
        &world.source,
        typst_core::entities::compiler_features::Features::html(),
        crate::export::HtmlSerializationMode::Crystalline,
    );
    let html = result.expect("posição local no html.frame deve convergir");
    assert!(html.contains("<svg"), "html.frame deve produzir SVG: {html:?}");
}

#[test]
fn p1493_bundle_misto_estabiliza_posicao_html_sem_contaminar_pagina() {
    use typst_core::entities::compiler_features::{Feature, Features};

    let world = mock_world(concat!(
        "#document(\"paged.pdf\")[\n",
        "  #context {\n",
        "    assert.eq(target(), \"paged\")\n",
        "    assert.eq(here().page(), 1)\n",
        "    [paged-control]\n",
        "  }\n",
        "]\n",
        "#document(\"island.html\")[\n",
        "  #html.frame(box(width: 100pt, height: 50pt, {\n",
        "    place(top + left, dx: 30pt, dy: 20pt, context {\n",
        "      assert.eq(target(), \"html\")\n",
        "      assert.eq(here().page(), none)\n",
        "      assert.eq(here().position(), (x: 30pt, y: 20pt))\n",
        "    })\n",
        "  }))\n",
        "]\n",
    ));
    let mut features = Features::empty();
    features.enable(Feature::Bundle);
    features.enable(Feature::Html);

    let files = compile_to_bundle_files(
        &world,
        &world.source,
        BundleCompileOptions {
            full_error: false,
            features,
            document_id: None,
            pdf_stream_mode: StreamMode::Verbose,
            pdf_serialization: PdfSerializationMode::Compact,
            pdf_tagged_override: None,
            pdf_pages_override: None,
            pdf_standard_override: None,
            png_ppi_override: None,
            html_serialization: crate::export::HtmlSerializationMode::Crystalline,
            pretty_override: None,
        },
    )
    .0
    .expect("bundle misto P1493 deve convergir");

    let paged = files
        .iter()
        .find(|file| file.path == "paged.pdf")
        .expect("bundle deve conter paged.pdf");
    let html = files
        .iter()
        .find(|file| file.path == "island.html")
        .expect("bundle deve conter island.html");
    assert!(!paged.is_html_document);
    assert!(html.is_html_document);
}

#[test]
fn p1493_descendente_unico_leitor_dispara_fixpoint_html() {
    let world = mock_world(concat!(
        "#html.frame(box(width: 100pt, height: 50pt, {\n",
        "  place(top + left, dx: 30pt, dy: 20pt, context {\n",
        "    context {\n",
        "      assert.eq(here().page(), none)\n",
        "      assert.eq(here().position(), (x: 30pt, y: 20pt))\n",
        "    }\n",
        "  })\n",
        "}))\n",
    ));

    let (result, _warnings) = compile_to_html_string_with_features_and_serialization(
        &world,
        &world.source,
        typst_core::entities::compiler_features::Features::html(),
        crate::export::HtmlSerializationMode::Crystalline,
    );
    let html = result.expect("leitor criado pelo contexto externo deve convergir");
    assert!(html.contains("<svg"), "html.frame deve produzir SVG: {html:?}");
}

#[test]
fn p1493_fase_html_permanece_latched_ate_store_esvaziar() {
    use typst_core::entities::compiler_features::{Feature, Features};

    let world = mock_world(concat!(
        "#document(\"island.html\")[\n",
        "  #context {\n",
        "    let found = query(<p1493-stale-location>)\n",
        "    if found.len() == 0 {\n",
        "      html.frame(box(width: 100pt, height: 50pt, {\n",
        "        place(top + left, dx: 30pt, dy: 20pt, context {\n",
        "          let loc = here()\n",
        "          let observed = loc.position()\n",
        "          [#metadata(loc) <p1493-stale-location>]\n",
        "        })\n",
        "      }))\n",
        "    } else {\n",
        "      let stale = found.first().value\n",
        "      let settled = stale.position() == none\n",
        "      [#html.frame(box(width: 1pt, height: 1pt, [#metadata(stale) <p1493-stale-location>])) #if settled [settled-after-empty]]\n",
        "    }\n",
        "  }\n",
        "]\n",
    ));
    let mut features = Features::empty();
    features.enable(Feature::Bundle);
    features.enable(Feature::Html);

    let files = compile_to_bundle_files(
        &world,
        &world.source,
        BundleCompileOptions {
            full_error: false,
            features,
            document_id: None,
            pdf_stream_mode: StreamMode::Verbose,
            pdf_serialization: PdfSerializationMode::Compact,
            pdf_tagged_override: None,
            pdf_pages_override: None,
            pdf_standard_override: None,
            png_ppi_override: None,
            html_serialization: crate::export::HtmlSerializationMode::Crystalline,
            pretty_override: None,
        },
    )
    .0
    .expect("store HTML nonempty→empty deve estabilizar");
    let html_file = files
        .iter()
        .find(|file| file.path == "island.html")
        .expect("bundle deve conter island.html");
    let html = String::from_utf8_lossy(&html_file.data);
    assert!(
        html.contains("settled-after-empty"),
        "a geração vazia deve ser observada antes de aceitar: {html:?}"
    );
}

#[test]
fn p1493_html_frame_position_preserva_place_com_resultado_visivel() {
    let world = mock_world(concat!(
        "#html.frame(box(width: 100pt, height: 50pt, {\n",
        "  place(top + left, dx: 30pt, dy: 20pt, context {\n",
        "    assert.eq(here().page(), none)\n",
        "    assert.eq(here().position(), (x: 30pt, y: 20pt))\n",
        "    [html-control]\n",
        "  })\n",
        "}))\n",
    ));

    let (result, _warnings) = compile_to_html_string_with_features_and_serialization(
        &world,
        &world.source,
        typst_core::entities::compiler_features::Features::html(),
        crate::export::HtmlSerializationMode::Crystalline,
    );
    result.expect("conteúdo visível não pode deslocar a posição do context");
}
#[test]
fn p1494_bundle_ignora_espaco_exterior_e_preserva_origem_no_body() {
    let body = Content::sequence(vec![
        Content::text("水"),
        Content::SpaceFromNewline,
        Content::text("果"),
    ]);
    let document =
        Content::document("one.typ".into(), body, None, None, vec![], None, vec![]);
    let root =
        Content::sequence(vec![Content::SpaceFromNewline, document, Content::Space]);
    let mut entries = Vec::new();
    collect_bundle_entries(&root, &mut entries).expect("bundle válido");
    assert_eq!(entries.len(), 1);
    let Content::Document { body, .. } = &entries[0] else {
        panic!("entrada deve manter Document");
    };
    let Content::Sequence(parts) = body.as_ref() else {
        panic!("body deve manter sequência lexical");
    };
    assert!(matches!(parts[1], Content::SpaceFromNewline));
}

#[test]
fn font_lifecycle_shape_resources_do_not_request_fonts() {
    struct NoFontWorld(MockWorld);
    impl World for NoFontWorld {
        fn library(&self) -> &Library {
            self.0.library()
        }
        fn book(&self) -> &FontBook {
            panic!("shapes must not acquire a font catalog")
        }
        fn main(&self) -> FileId {
            self.0.main()
        }
        fn source(&self, id: FileId) -> FileResult<Source> {
            self.0.source(id)
        }
        fn file(&self, id: FileId) -> FileResult<Bytes> {
            self.0.file(id)
        }
        fn font(&self, _: usize) -> Option<Font> {
            panic!("shapes must not load a font")
        }
        fn today(
            &self,
            _: Option<typst_core::entities::duration::Duration>,
        ) -> Option<Datetime> {
            None
        }
    }
    let world = NoFontWorld(mock_world(
        "#set page(width: 64pt, height: 64pt)\n#rect(width: 10pt, height: 10pt, fill: blue)",
    ));
    let source = world.source(world.main()).unwrap();
    // Layout owns baseline metrics; this test isolates export resource demand.
    let mut timings = Timings::default();
    let (result, _) =
        compile_to_paged_document_full_error(&world.0, &source, false, &mut timings);
    let doc = result.expect("shape layout must succeed");
    assert!(!doc.pages.is_empty());
    let combos = collect_fonts_from_doc(&doc, &world);
    assert!(combos.is_empty());
    assert!(resolve_fonts(&combos, &world).is_empty());
    assert!(resolve_export_fonts(&doc, &world).unwrap().is_empty());
}

#[test]
fn infra_axis_gate_unknown_axis_preserves_bytes() {
    use typst_core::entities::layout_types::{Point, Pt, TextStyle};
    let bytes = include_bytes!("../../fixtures/fonts/UbuntuSans-Variable.ttf");
    let info = crate::fonts::font_info_from_bytes(bytes, 0).unwrap();
    let face = ttf_parser::Face::parse(bytes, 0).unwrap();
    assert!(face
        .variation_axes()
        .into_iter()
        .any(|axis| axis.tag == ttf_parser::Tag::from_bytes(b"wght")));
    assert!(!face
        .variation_axes()
        .into_iter()
        .any(|axis| axis.tag == ttf_parser::Tag::from_bytes(b"ZZZZ")));
    let world =
        crate::world::SystemWorld::for_eval(std::env::temp_dir()).with_fonts(vec![
            crate::fonts::FontSlot::new_embedded(
                "<UbuntuSans fixture>".into(),
                bytes.to_vec(),
            ),
        ]);
    let doc_for = |tag: [u8; 4], value: f32| {
        PagedDocument::new(vec![page_with(vec![FrameItem::Text {
            pos: Point::ZERO,
            text: "Axis control".into(),
            style: TextStyle {
                font: Some(FontList::single(info.family.clone().into())),
                variations: Some(FontVariations(vec![(tag, value)])),
                ..TextStyle::regular(Pt(12.0))
            },
            bidi: None,
        }])])
    };
    let unknown = resolve_export_fonts(&doc_for(*b"ZZZZ", 1.0), &world)
        .expect("unknown axes must not require an instancer");
    assert_eq!(unknown.len(), 1);
    assert_eq!(unknown[0].1.as_slice(), bytes);
    if !variable_font_instancer_available() {
        let error = resolve_export_fonts(&doc_for(*b"wght", 700.0), &world)
            .expect_err("matching axes still require an instancer");
        assert!(error.described().starts_with("VariableFontRequiresInstancing("));
    }
}

#[test]
fn unchanged_context_session_preserves_carrier() {
    let world = mock_world("Hello");
    let content = Content::Sequence(
        vec![Content::heading(1, Content::text("Original")), Content::text("Tail")]
            .into(),
    );
    let intr = introspect_with_introspector(&content);
    let (result, warnings) = context_stabilization::prepare(
        content.clone(),
        &intr,
        &world,
        &world.source,
        false,
        typst_core::entities::compiler_features::Features::default(),
        None,
    );
    let prepared = result.unwrap();
    assert!(warnings.is_empty());
    assert!(
        prepared.settled.is_none(),
        "an unselected session must not retain a layout cache"
    );
    assert_eq!(prepared.content.plain_text(), content.plain_text());
    let (Content::Sequence(before), Content::Sequence(after)) =
        (&content, &prepared.content)
    else {
        panic!("expected sequences")
    };
    assert!(
        Arc::ptr_eq(before, after),
        "a session without producers must preserve its carrier"
    );
}

#[test]
fn unchanged_outline_phase_preserves_carrier_and_index() {
    let world = mock_world("Hello");
    let content = Content::Sequence(
        vec![Content::heading(1, Content::text("Original")), Content::text("Tail")]
            .into(),
    );
    let intr = introspect_with_introspector(&content);
    let (result, warnings) =
        paged::realize_outlines_for_pipeline(&content, &intr, &world, &world.source);
    let (output, index) = result.unwrap();
    assert!(warnings.is_empty());
    assert_eq!(
        index.query_by_kind(ElementKind::Heading),
        intr.query_by_kind(ElementKind::Heading)
    );
    let (Content::Sequence(before), Content::Sequence(after)) = (&content, &output)
    else {
        panic!("expected sequences")
    };
    assert!(
        Arc::ptr_eq(before, after),
        "a phase without outline transformations must preserve its carrier"
    );
}

thread_local! {
    static INITIAL_LAYOUT_CALLS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

pub(super) fn record_initial_layout_call() {
    INITIAL_LAYOUT_CALLS.with(|count| count.set(count.get() + 1));
}

#[test]
fn independent_table_reuses_first_layout_and_binds_all_pages() {
    let world = mock_world(
        "#set page(width: 200pt, height: 120pt, margin: 10pt)\n#set text(font: \"Libertinus Serif\", size: 10pt)\n#table(columns: 2, ..range(40).map(i => [Cell #i]))",
    );
    INITIAL_LAYOUT_CALLS.with(|count| count.set(0));
    let mut timings = Timings::default();
    let (result, _) =
        compile_to_paged_document_full_error(&world, &world.source, false, &mut timings);
    let doc = result.expect("table must compile");
    assert!(doc.pages.len() > 1, "fixture must exercise multiple pages");
    assert!(doc.plain_text().contains("Cell") && doc.plain_text().contains("39"));
    for (index, page) in doc.pages.iter().enumerate() {
        assert_eq!(page.logical_number, index + 1);
    }
    INITIAL_LAYOUT_CALLS.with(|count| {
        assert_eq!(
            count.get(),
            1,
            "independent table must reuse complete first candidate"
        )
    });
}

#[test]
fn local_cell_fill_reuses_first_layout_without_page_dependencies() {
    let world = mock_world(
        "#set page(width: 200pt, height: 120pt, margin: 10pt)\n\
         #set text(font: \"Libertinus Serif\", size: 10pt)\n\
         #let c = { set table.cell(fill: red); table.cell[Local] }\n\
         #table(columns: 2, ..range(40).map(_ => c))",
    );
    INITIAL_LAYOUT_CALLS.with(|count| count.set(0));
    let mut timings = Timings::default();
    let (result, _) =
        compile_to_paged_document_full_error(&world, &world.source, false, &mut timings);
    let doc = result.expect("local cell table must compile");
    assert!(doc.pages.len() > 1);
    assert_eq!(doc.plain_text().matches("Local").count(), 40);
    INITIAL_LAYOUT_CALLS.with(|count| assert_eq!(count.get(), 1));
}

#[test]
fn local_cell_show_recipe_keeps_numbering_fixpoint() {
    let world = mock_world(
        "#let c = { show table.cell: it => it; set table.cell(fill: red); table.cell[Local] }\n\
         #table(columns: 2, ..range(4).map(_ => c))",
    );
    INITIAL_LAYOUT_CALLS.with(|count| count.set(0));
    let mut timings = Timings::default();
    let (result, _) =
        compile_to_paged_document_full_error(&world, &world.source, false, &mut timings);
    let doc = result.expect("local show recipe must compile");
    assert_eq!(doc.plain_text().matches("Local").count(), 4);
    INITIAL_LAYOUT_CALLS.with(|count| assert_eq!(count.get(), 2));
}

#[test]
fn numbered_table_keeps_second_layout() {
    let world = mock_world(
        "#set page(numbering: \"1 / 1\")\n#table(columns: 2, [A], [B], [C], [D])",
    );
    INITIAL_LAYOUT_CALLS.with(|count| count.set(0));
    let mut timings = Timings::default();
    let (result, _) =
        compile_to_paged_document_full_error(&world, &world.source, false, &mut timings);
    let doc = result.expect("numbered table must compile");
    assert_eq!(doc.pages.len(), 1);
    assert_eq!(frame_items_text(&doc.pages[0].foreground), "1 / 1");
    let body = frame_items_text(&doc.pages[0].items);
    for cell in ["A", "B", "C", "D"] {
        assert_eq!(body.matches(cell).count(), 1, "{body:?}");
    }
    // The historical name refers to the ordinary route, superseded here by
    // the approved physical protocol. Keep language acceptance above intact.
    INITIAL_LAYOUT_CALLS.with(|count| assert_eq!(count.get(), 0));
}

#[test]
fn initial_layout_proof_rejects_hidden_and_unknown_dependencies() {
    use typst_core::entities::content::{RealizedContent, SetPageDelta};
    use typst_core::entities::page_running::PageMarginal;
    assert!(paged::initial_layout_independent(&Content::text("ready")));
    let header = Content::SetPage(Arc::new(SetPageDelta {
        header: Some(PageMarginal::Content(Arc::new(Content::text("hidden")))),
        ..SetPageDelta::default()
    }));
    assert!(!paged::initial_layout_independent(&header));
    let background = Content::SetPage(Arc::new(SetPageDelta {
        background: Some(Some(Arc::new(Content::text("layer")))),
        ..SetPageDelta::default()
    }));
    assert!(!paged::initial_layout_independent(&background));
    let heading = Content::heading(1, Content::text("origin"));
    let realized = Content::Realized(Arc::new(RealizedContent {
        original: heading.clone(),
        visual: Content::text("ready"),
    }));
    assert!(!paged::initial_layout_independent(&heading));
    assert!(!paged::initial_layout_independent(&realized));
    let styles = typst_core::entities::style::Styles::new()
        .push_custom("par.line.numbering", Value::Str("1".into()));
    assert!(!paged::initial_layout_independent(&Content::styled(
        Content::text("ready"),
        styles
    )));
}

#[test]
fn page_display_uses_realized_logical_page_at_each_context() {
    for (prefix, expected) in
        [("", ["1", "2"]), ("#counter(page).update(7)\n", ["7", "8"])]
    {
        for expression in [
            "counter(page).display()",
            "counter(page).display(\"1\")",
            "counter(page).display(n => str(n))",
        ] {
            let program = format!(
                "{prefix}#context {expression}\n#pagebreak()\n#context {expression}"
            );
            let w = mock_world(&program);
            let doc = compile_to_paged_document_full_error(
                &w,
                &w.source,
                false,
                &mut Timings::default(),
            )
            .0
            .expect("page context should compile");
            assert_eq!(
                doc.pages
                    .iter()
                    .map(|p| frame_items_text(&p.items))
                    .collect::<Vec<_>>(),
                expected,
                "{program}"
            );
        }
    }
}

#[test]
fn page_display_does_not_replace_nonpage_counter_state() {
    let w = mock_world(
        "#counter(\"custom\").update(3)\n#context counter(\"custom\").display(\"1\")",
    );
    let doc = compile_to_paged_document_full_error(
        &w,
        &w.source,
        false,
        &mut Timings::default(),
    )
    .0
    .expect("custom counter should compile");
    assert_eq!(frame_items_text(&doc.pages[0].items), "3");
}

#[test]
fn page_snapshot_current_and_final_follow_physical_pages_and_causal_updates() {
    for (program, expected) in [
        (
            "#context [B#counter(page).display(\"1 / 1\", both: true) F#counter(page).final().first()]",
            vec!["B1/1F1"],
        ),
        (
            "#context counter(page).display(\"1 / 1\", both: true)\n#pagebreak()\n#context counter(page).final().first()",
            vec!["1/2", "2"],
        ),
        (
            "#counter(page).update(7)\n#context counter(page).display(\"1 / 1\", both: true)\n#pagebreak()\n#context counter(page).final().first()",
            vec!["7/8", "8"],
        ),
        (
            "#context counter(page).display(\"1 / 1\", both: true)\n#pagebreak()\n#counter(page).update(7)\n#context counter(page).display(\"1 / 1\", both: true)",
            vec!["1/7", "7/7"],
        ),
        (
            "#context [B#counter(page).display(\"1 / 1\", both: true) F#counter(page).final().first()]\n#counter(page).step()",
            vec!["B1/2F2"],
        ),
        (
            "#context counter(page).display(\"1 / 1\", both: true)\n#pagebreak()\n#counter(page).update(n => n + 5)\n#context counter(page).get().first()",
            vec!["1/7", "7"],
        ),
        ("#context counter(page).final().first()\n#pagebreak()\nLast", vec!["2", "Last"]),
        (
            "#counter(page).update(())\n#context [G#repr(counter(page).get()) F#repr(counter(page).final())]\n#pagebreak()\n#context [G#repr(counter(page).get()) F#repr(counter(page).final())]",
            vec!["G(0,)F(1,)", "G(1,)F(1,)"],
        ),
        (
            "#counter(page).update((7, 2))\n#context [G#repr(counter(page).get()) F#repr(counter(page).final())]\n#pagebreak()\n#context [G#repr(counter(page).get()) F#repr(counter(page).final())]",
            vec!["G(7,)F(8,)", "G(8,)F(8,)"],
        ),
    ] {
        let world = mock_world(program);
        let doc = compile_to_paged_document_full_error(
            &world,
            &world.source,
            false,
            &mut Timings::default(),
        )
        .0
        .expect(program);
        assert_eq!(
            doc.pages
                .iter()
                .map(|p| frame_items_text(&p.items))
                .collect::<Vec<_>>(),
            expected,
            "{program}"
        );
    }
}

#[test]
fn page_snapshot_html_final_preserves_manual_updates() {
    let world =
        mock_world("#counter(page).update(7)\n#context counter(page).final().first()");
    let html = compile_to_html_string_with_features_and_serialization(
        &world,
        &world.source,
        typst_core::entities::compiler_features::Features::html(),
        crate::export::HtmlSerializationMode::Crystalline,
    )
    .0
    .expect("HTML page counter");
    assert!(html.contains(">7<"), "{html}");
}

#[test]
fn page_snapshot_retention_keeps_one_complete_generation() {
    use typst_core::entities::location::Location;
    for cells in [4, 320] {
        let program = format!(
            "#context counter(page).final().first()\n#table(columns: 4, ..range({cells}).map(i => [Cell #i]))\n#pagebreak()\nLast"
        );
        let world = mock_world(&program);
        let paged::PagedCompilation { document: doc, introspector: intr } =
            compile_to_paged_document_full_error_and_features_with_introspector(
                &world,
                &world.source,
                false,
                typst_core::entities::compiler_features::Features::default(),
                &mut Timings::default(),
            )
            .0
            .expect("retained snapshot");
        assert!(!intr.page_counter_values.is_empty());
        assert!(intr
            .page_counter_values
            .keys()
            .all(|loc| intr.page_counter_final_values.contains_key(loc)));
        assert!(intr
            .page_counter_final_values
            .values()
            .all(|value| value == &vec![doc.pages.len()]));
        let entries =
            intr.page_counter_values.len() + intr.page_counter_final_values.len();
        let slots = intr.page_counter_values.capacity()
            + intr.page_counter_final_values.capacity();
        let payload = intr
            .page_counter_values
            .values()
            .chain(intr.page_counter_final_values.values())
            .map(|v| v.capacity() * std::mem::size_of::<usize>())
            .sum::<usize>();
        let lower_bound = std::mem::size_of_val(&intr.page_counter_values)
            + std::mem::size_of_val(&intr.page_counter_final_values)
            + slots * std::mem::size_of::<(Location, Vec<usize>)>()
            + payload;
        eprintln!(
            "PAGE_RETENTION cells={cells} pages={} entries={entries} slots={slots} vector_bytes={payload} known_reserved_bytes={lower_bound}",
            doc.pages.len()
        );
    }
}

#[test]
fn page_snapshot_failed_callback_does_not_poison_later_compilation() {
    let mut world = mock_world(
        "#counter(page).update(n => false)\n#context counter(page).final().first()",
    );
    let bad = compile_to_paged_document_full_error(
        &world,
        &world.source,
        false,
        &mut Timings::default(),
    )
    .0;
    assert!(bad.is_err(), "an invalid Page callback must fail");
    world.source = Source::new(
        world.source.id(),
        "#context counter(page).display(\"1 / 1\", both: true)\n#pagebreak()\nLast"
            .into(),
    )
    .expect("valid Source test fixture");
    let doc = compile_to_paged_document_full_error(
        &world,
        &world.source,
        false,
        &mut Timings::default(),
    )
    .0
    .expect("recovery in the same World");
    assert_eq!(frame_items_text(&doc.pages[0].items), "1/2");
    assert_eq!(doc.pages.len(), 2);
}

thread_local! {
    static UNCACHED_LAYOUT_METRICS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

pub(super) fn record_uncached_layout_metrics() {
    UNCACHED_LAYOUT_METRICS.with(|count| count.set(count.get() + 1));
}

#[test]
fn selected_context_shares_metric_cache_across_layout_attempts() {
    let world = mock_world(
        "#let c = counter(heading.where(level: 1))\n#context [#c.final() #table(columns: 2, ..range(64).map(i => [Cell #i]))]",
    );
    UNCACHED_LAYOUT_METRICS.with(|count| count.set(0));
    INITIAL_LAYOUT_CALLS.with(|count| count.set(0));
    let doc = compile_to_paged_document_full_error(
        &world,
        &world.source,
        false,
        &mut Timings::default(),
    )
    .0
    .expect("selected contextual table");
    assert!(doc.plain_text().contains("Cell") && doc.plain_text().contains("63"));
    assert!(
        INITIAL_LAYOUT_CALLS.with(|count| count.get()) >= 2,
        "fixture must exercise multiple layout attempts"
    );
    for (index, page) in doc.pages.iter().enumerate() {
        assert_eq!(page.logical_number, index + 1);
    }
    UNCACHED_LAYOUT_METRICS.with(|count| {
        assert_eq!(count.get(), 0, "selected attempts must share the session cache")
    });
}

thread_local! {
    static UNCACHED_RECONCILIATION_METRICS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

pub(super) fn record_uncached_reconciliation_metrics() {
    UNCACHED_RECONCILIATION_METRICS.with(|count| count.set(count.get() + 1));
}

#[test]
fn selected_context_retains_metrics_until_final_reconciliation() {
    let world = mock_world(
        "#let c = counter(heading.where(level: 1))\n#context [#c.final() #table(columns: 2, ..range(64).map(i => [Cell #i]))]",
    );
    UNCACHED_RECONCILIATION_METRICS.with(|count| count.set(0));
    let doc = compile_to_paged_document_full_error(
        &world,
        &world.source,
        false,
        &mut Timings::default(),
    )
    .0
    .expect("selected contextual table");
    assert!(doc.plain_text().contains("Cell") && doc.plain_text().contains("63"));
    for (index, page) in doc.pages.iter().enumerate() {
        assert_eq!(page.logical_number, index + 1);
    }
    UNCACHED_RECONCILIATION_METRICS.with(|count| {
        assert_eq!(count.get(), 0, "reconciliation must borrow the selected layout cache")
    });
}

thread_local! {
    static UNCACHED_BIDI_METRICS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

pub(super) fn record_uncached_bidi_metrics() {
    UNCACHED_BIDI_METRICS.with(|count| count.set(count.get() + 1));
}

#[test]
fn selected_context_retains_metrics_until_bidi() {
    let world = mock_world(
        "#set text(dir: rtl, lang: \"ar\")\n#let c = counter(heading.where(level: 1))\n#context { let _ = c.final(); [مرحبا بالعالم ABC 123] }",
    );
    UNCACHED_BIDI_METRICS.with(|count| count.set(0));
    INITIAL_LAYOUT_CALLS.with(|count| count.set(0));
    let doc = compile_to_paged_document_full_error(
        &world,
        &world.source,
        false,
        &mut Timings::default(),
    )
    .0
    .expect("selected RTL context");
    assert!(doc.plain_text().contains("مرحبا") && doc.plain_text().contains("123"));
    assert!(INITIAL_LAYOUT_CALLS.with(|count| count.get()) >= 2);
    for (index, page) in doc.pages.iter().enumerate() {
        assert_eq!(page.logical_number, index + 1);
    }
    UNCACHED_BIDI_METRICS.with(|count| {
        assert_eq!(count.get(), 0, "bidi must borrow the selected layout cache")
    });
}

#[test]
fn bidi_complete_context_reaches_pipeline_for_mixed_source() {
    let src = "#set page(width: 220pt, height: 600pt, margin: 20pt)\n#set text(dir: rtl)\nABC 123 مرحبا";
    let doc = p1502_compile_paged(src);

    assert!(
        doc.pages[0]
            .items
            .iter()
            .filter(|i| matches!(
                i,
                FrameItem::Text { .. }
                    | FrameItem::TextShaped { .. }
                    | FrameItem::TextSeparator { .. }
            ))
            .all(|i| crate::bidi_context::span(i).is_some()),
        "entire textual pipeline paragraph must preserve certified origin"
    );
}

#[test]
fn expression_source_identity_context_errors_and_warnings_keep_their_sources() {
    let expression = Source::new_with_parser(
        FileId::from_raw(NonZeroU16::new(2).unwrap()),
        "missing".into(),
        typst_core::compiler::parse::parse_code,
    )
    .expect("valid Source test fixture");
    let features = typst_core::entities::compiler_features::Features::empty();
    let world = mock_world("#document_missing");
    let (result, _) =
        eval_source_with_document_features(&world, &world.source, &expression, features);
    let errors = result.unwrap_err();
    assert!(errors.iter().all(|e| e.span.id() == Some(world.main())));
    let world = mock_world("**\n= Document");
    let (result, warnings) =
        eval_source_with_document_features(&world, &world.source, &expression, features);
    assert!(result
        .unwrap_err()
        .iter()
        .all(|e| e.span.id() == Some(expression.id())));
    assert!(warnings.iter().any(
        |e| e.described() == "NoTextWithinStars" && e.span.id() == Some(world.main())
    ));
}

#[test]
fn expression_source_identity_document_program_runs_once() {
    struct CountingWorld {
        inner: MockWorld,
        reads: std::sync::atomic::AtomicUsize,
    }
    impl World for CountingWorld {
        fn library(&self) -> &Library {
            self.inner.library()
        }
        fn book(&self) -> &FontBook {
            self.inner.book()
        }
        fn main(&self) -> FileId {
            self.inner.main()
        }
        fn source(&self, id: FileId) -> FileResult<Source> {
            self.inner.source(id)
        }
        fn file(&self, _: FileId) -> FileResult<Bytes> {
            Err(FileError::NotFound(Default::default()))
        }
        fn font(&self, _: usize) -> Option<Font> {
            None
        }
        fn today(
            &self,
            _: Option<typst_core::entities::duration::Duration>,
        ) -> Option<Datetime> {
            None
        }
        fn resolve_path(
            &self,
            file: FileId,
            path: &str,
        ) -> Result<
            typst_core::entities::path::RootedPath,
            typst_core::entities::source_result::Message,
        > {
            assert_eq!(file, self.main());
            Ok(typst_core::entities::path::RootedPath::new(
                typst_core::entities::path::VirtualRoot::Project,
                typst_core::entities::path::VirtualPath::new(path).unwrap(),
            ))
        }
        fn read_path(
            &self,
            _: &typst_core::entities::path::RootedPath,
        ) -> Result<Arc<Vec<u8>>, typst_core::entities::source_result::Message> {
            self.reads.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            Ok(Arc::new(b"marker".to_vec()))
        }
    }
    let world = CountingWorld {
        inner: mock_world("#let probe = read(\"marker.txt\")\n= Document"),
        reads: std::sync::atomic::AtomicUsize::new(0),
    };
    let expression = Source::new_with_parser(
        FileId::from_raw(NonZeroU16::new(2).unwrap()),
        "query(heading).len()".into(),
        typst_core::compiler::parse::parse_code,
    )
    .expect("valid Source test fixture");
    let (result, _) = eval_source_with_document_features(
        &world,
        &world.inner.source,
        &expression,
        typst_core::entities::compiler_features::Features::empty(),
    );
    assert_eq!(result.unwrap(), Value::Int(1));
    assert_eq!(world.reads.load(std::sync::atomic::Ordering::Relaxed), 1);
    let reading = Source::new_with_parser(
        expression.id(),
        "read(\"marker.txt\")".into(),
        typst_core::compiler::parse::parse_code,
    )
    .expect("valid Source test fixture");
    let (result, _) = eval_source_with_sink_features(
        &world,
        &reading,
        typst_core::entities::compiler_features::Features::empty(),
    );
    assert_eq!(result.unwrap(), Value::Str("marker".into()));
    assert_eq!(world.reads.load(std::sync::atomic::Ordering::Relaxed), 2);
}

#[test]
fn query_compiled_context_reports_callback_and_retains_final_metadata_and_warning() {
    let world = mock_world("#let bad() = unknown\n#context bad()");
    let (result, warnings) = compile_query_context(&world, &world.source);
    assert!(warnings.is_empty());
    let errors = result.unwrap_err();
    assert!(errors[0].described().contains("UnknownVariable(unknown)"));
    assert_eq!(errors[0].span.id(), Some(world.source.id()));
    assert!(!errors[0].trace.is_empty(), "callback trace must survive compilation");

    let world = mock_world("**\n#context metadata(\"context-value\")");
    let (result, warnings) = compile_query_context(&world, &world.source);
    let intr = result.unwrap();
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    let values = intr.query_metadata();
    assert_eq!(values.len(), 1);
    assert!(matches!(&values[0], Value::Str(value) if value == "context-value"));
}

#[test]
fn context_frontier_text_context_global() {
    let world = mock_world(
        r###"#show "A":[L]
#let c=context[A]
#show "A":[R]
#c"###,
    );
    let (result, _) = compile_to_paged_document_full_error(
        &world,
        &world.source,
        false,
        &mut Timings::default(),
    );
    let text = result.expect("contextual recipe must compile").plain_text();
    assert_eq!(text.trim(), "R");
    let html = compile_to_html_string_with_features_and_serialization(
        &world,
        &world.source,
        typst_core::entities::compiler_features::Features::html(),
        crate::export::HtmlSerializationMode::Crystalline,
    )
    .0
    .expect("contextual recipe must compile as HTML");
    assert!(html.contains(">R<"), "{html}");
}

#[test]
fn context_frontier_text_context_local() {
    let world = mock_world(
        r###"#let c=[#show "A":[L]
#context[A]]
#show "A":[R]
#c"###,
    );
    let (result, _) = compile_to_paged_document_full_error(
        &world,
        &world.source,
        false,
        &mut Timings::default(),
    );
    let text = result.expect("contextual recipe must compile").plain_text();
    assert_eq!(text.trim(), "L");
    let html = compile_to_html_string_with_features_and_serialization(
        &world,
        &world.source,
        typst_core::entities::compiler_features::Features::html(),
        crate::export::HtmlSerializationMode::Crystalline,
    )
    .0
    .expect("contextual recipe must compile as HTML");
    assert!(html.contains(">L<"), "{html}");
}

#[test]
fn context_frontier_text_created_before_rule() {
    let world = mock_world(
        r###"#let c=context[A]
#show "A":[R]
#c"###,
    );
    let (result, _) = compile_to_paged_document_full_error(
        &world,
        &world.source,
        false,
        &mut Timings::default(),
    );
    let text = result.expect("contextual recipe must compile").plain_text();
    assert_eq!(text.trim(), "R");
    let html = compile_to_html_string_with_features_and_serialization(
        &world,
        &world.source,
        typst_core::entities::compiler_features::Features::html(),
        crate::export::HtmlSerializationMode::Crystalline,
    )
    .0
    .expect("contextual recipe must compile as HTML");
    assert!(html.contains(">R<"), "{html}");
}

#[test]
fn context_frontier_text_local_inside_context() {
    let world = mock_world(
        r###"#show "A":[R]
#context { show "A":[L]; [A] }"###,
    );
    let (result, _) = compile_to_paged_document_full_error(
        &world,
        &world.source,
        false,
        &mut Timings::default(),
    );
    let text = result.expect("contextual recipe must compile").plain_text();
    assert_eq!(text.trim(), "L");
    let html = compile_to_html_string_with_features_and_serialization(
        &world,
        &world.source,
        typst_core::entities::compiler_features::Features::html(),
        crate::export::HtmlSerializationMode::Crystalline,
    )
    .0
    .expect("contextual recipe must compile as HTML");
    assert!(html.contains(">L<"), "{html}");
}

#[test]
fn context_frontier_text_nested_context() {
    let world = mock_world(
        r###"#show "A":[R]
#context [#context[A]]"###,
    );
    let (result, _) = compile_to_paged_document_full_error(
        &world,
        &world.source,
        false,
        &mut Timings::default(),
    );
    let text = result.expect("contextual recipe must compile").plain_text();
    assert_eq!(text.trim(), "R");
    let html = compile_to_html_string_with_features_and_serialization(
        &world,
        &world.source,
        typst_core::entities::compiler_features::Features::html(),
        crate::export::HtmlSerializationMode::Crystalline,
    )
    .0
    .expect("contextual recipe must compile as HTML");
    assert!(html.contains(">R<"), "{html}");
}

#[test]
fn context_frontier_text_local_nested_context() {
    let world = mock_world(
        r###"#let c=[#show "A":[L]
#context [#context[A]]]
#show "A":[R]
#c"###,
    );
    let (result, _) = compile_to_paged_document_full_error(
        &world,
        &world.source,
        false,
        &mut Timings::default(),
    );
    let text = result.expect("contextual recipe must compile").plain_text();
    assert_eq!(text.trim(), "L");
    let html = compile_to_html_string_with_features_and_serialization(
        &world,
        &world.source,
        typst_core::entities::compiler_features::Features::html(),
        crate::export::HtmlSerializationMode::Crystalline,
    )
    .0
    .expect("contextual recipe must compile as HTML");
    assert!(html.contains(">L<"), "{html}");
}

#[test]
fn context_frontier_text_regex_context() {
    let world = mock_world(
        r###"#show regex("A+"):it=>[R]
#context[AAA]"###,
    );
    let (result, _) = compile_to_paged_document_full_error(
        &world,
        &world.source,
        false,
        &mut Timings::default(),
    );
    let text = result.expect("contextual recipe must compile").plain_text();
    assert_eq!(text.trim(), "R");
    let html = compile_to_html_string_with_features_and_serialization(
        &world,
        &world.source,
        typst_core::entities::compiler_features::Features::html(),
        crate::export::HtmlSerializationMode::Crystalline,
    )
    .0
    .expect("contextual recipe must compile as HTML");
    assert!(html.contains(">R<"), "{html}");
}

#[test]
fn context_frontier_text_hidden_context() {
    let world = mock_world(
        r###"#show strong:[H]
#show "A":it=>panic("hidden")
#context[*A*]"###,
    );
    let (result, _) = compile_to_paged_document_full_error(
        &world,
        &world.source,
        false,
        &mut Timings::default(),
    );
    let text = result.expect("contextual recipe must compile").plain_text();
    assert_eq!(text.trim(), "H");
    let html = compile_to_html_string_with_features_and_serialization(
        &world,
        &world.source,
        typst_core::entities::compiler_features::Features::html(),
        crate::export::HtmlSerializationMode::Crystalline,
    )
    .0
    .expect("contextual recipe must compile as HTML");
    assert!(html.contains(">H<"), "{html}");
}

#[test]
fn context_frontier_text_context_product() {
    let world = mock_world(
        r###"#show "A":[AA]
#context[A]"###,
    );
    let (result, _) = compile_to_paged_document_full_error(
        &world,
        &world.source,
        false,
        &mut Timings::default(),
    );
    let text = result.expect("contextual recipe must compile").plain_text();
    assert_eq!(text.trim(), "AA");
    let html = compile_to_html_string_with_features_and_serialization(
        &world,
        &world.source,
        typst_core::entities::compiler_features::Features::html(),
        crate::export::HtmlSerializationMode::Crystalline,
    )
    .0
    .expect("contextual recipe must compile as HTML");
    assert!(html.contains(">AA<"), "{html}");
}

#[test]
fn context_frontier_text_styled_context() {
    let world = mock_world(
        r###"#show "A":[R]
#context text(fill:red)[A]"###,
    );
    let (result, _) = compile_to_paged_document_full_error(
        &world,
        &world.source,
        false,
        &mut Timings::default(),
    );
    let text = result.expect("contextual recipe must compile").plain_text();
    assert_eq!(text.trim(), "R");
    let html = compile_to_html_string_with_features_and_serialization(
        &world,
        &world.source,
        typst_core::entities::compiler_features::Features::html(),
        crate::export::HtmlSerializationMode::Crystalline,
    )
    .0
    .expect("contextual recipe must compile as HTML");
    assert!(html.contains(">R<"), "{html}");
}

#[test]
fn context_occurrence_equation_one() {
    let world = mock_world(
        r###"#show math.equation.where():it=>[EQ]
#context math.frac([1],[2])
#context[Q#query(math.equation).len()]"###,
    );
    let (result, _) = compile_to_paged_document_full_error(
        &world,
        &world.source,
        false,
        &mut Timings::default(),
    );
    let doc = result.expect("distinct contextual occurrences and aliases must compile");
    assert_eq!(doc.plain_text().split_whitespace().collect::<String>(), "EQQ1");
}

#[test]
fn context_occurrence_equation_two() {
    let world = mock_world(
        r###"#show math.equation.where():it=>[EQ]
#context math.frac([1],[2])
#context math.frac([3],[4])
#context[Q#query(math.equation).len()]"###,
    );
    let (result, _) = compile_to_paged_document_full_error(
        &world,
        &world.source,
        false,
        &mut Timings::default(),
    );
    let doc = result.expect("distinct contextual occurrences and aliases must compile");
    assert_eq!(doc.plain_text().split_whitespace().collect::<String>(), "EQEQQ2");
}

#[test]
fn context_occurrence_equation_heading_prefix() {
    let world = mock_world(
        r###"#show heading:it=>it
= H
#show math.equation.where():it=>[EQ]
#context math.frac([1],[2])
#context[Q#query(math.equation).len()]"###,
    );
    let (result, _) = compile_to_paged_document_full_error(
        &world,
        &world.source,
        false,
        &mut Timings::default(),
    );
    let doc = result.expect("distinct contextual occurrences and aliases must compile");
    assert_eq!(doc.plain_text().split_whitespace().collect::<String>(), "HEQQ1");
}

#[test]
fn context_occurrence_equation_locations() {
    let world = mock_world(
        r###"#show math.equation.where():it=>context [#query(math.equation).position(e=>e.location()==it.location())]
#context math.frac([1],[2])
#context math.frac([3],[4])"###,
    );
    let (result, _) = compile_to_paged_document_full_error(
        &world,
        &world.source,
        false,
        &mut Timings::default(),
    );
    let doc = result.expect("distinct contextual occurrences and aliases must compile");
    assert_eq!(doc.plain_text().split_whitespace().collect::<String>(), "01");
}

#[test]
fn context_occurrence_equation_equal_two() {
    let world = mock_world(
        r###"#show math.equation.where():it=>[EQ]
#context math.frac([1],[2])
#context math.frac([1],[2])
#context[Q#query(math.equation).len()]"###,
    );
    let (result, _) = compile_to_paged_document_full_error(
        &world,
        &world.source,
        false,
        &mut Timings::default(),
    );
    let doc = result.expect("distinct contextual occurrences and aliases must compile");
    assert_eq!(doc.plain_text().split_whitespace().collect::<String>(), "EQEQQ2");
}

#[test]
fn context_occurrence_equation_nested_contexts() {
    let world = mock_world(
        r###"#show math.equation.where():it=>[EQ]
#context [#context math.frac([1],[2])]
#context [#context math.frac([3],[4])]
#context[Q#query(math.equation).len()]"###,
    );
    let (result, _) = compile_to_paged_document_full_error(
        &world,
        &world.source,
        false,
        &mut Timings::default(),
    );
    let doc = result.expect("distinct contextual occurrences and aliases must compile");
    assert_eq!(doc.plain_text().split_whitespace().collect::<String>(), "EQEQQ2");
}

#[test]
fn context_occurrence_equation_alias_count() {
    let world = mock_world(
        r###"#show math.equation.where():it=>[#it#it]
#context math.frac([1],[2])
#context math.frac([3],[4])
#context[Q#query(math.equation).len()]"###,
    );
    let (result, _) = compile_to_paged_document_full_error(
        &world,
        &world.source,
        false,
        &mut Timings::default(),
    );
    let doc = result.expect("distinct contextual occurrences and aliases must compile");
    assert!(doc
        .plain_text()
        .split_whitespace()
        .collect::<String>()
        .ends_with("Q2"));
}

#[test]
fn context_occurrence_equation_generated() {
    let world = mock_world(
        r###"#show math.equation.where(block:false):it=>math.equation([x],block:true)
#context math.frac([1],[2])
#context math.frac([3],[4])
#context[Q#query(math.equation).len()]"###,
    );
    let (result, _) = compile_to_paged_document_full_error(
        &world,
        &world.source,
        false,
        &mut Timings::default(),
    );
    let doc = result.expect("distinct contextual occurrences and aliases must compile");
    assert_eq!(doc.plain_text().split_whitespace().collect::<String>(), "xxQ4");
}

#[test]
fn context_occurrence_equation_grow_selected_query() {
    let world = mock_world(
        r###"#set heading(numbering:"1.")
= H
#show math.equation.where():it=>[EQ]
#context { if counter(heading.where(level:1)).final() == (0,) { math.frac([1],[2]) } else { [#math.frac([1],[2]) #math.frac([3],[4])] } }
#context { let _ = counter(heading.where(level:1)).final(); [Q#query(math.equation).len()] }"###,
    );
    let (result, _) = compile_to_paged_document_full_error(
        &world,
        &world.source,
        false,
        &mut Timings::default(),
    );
    let doc = result.expect("distinct contextual occurrences and aliases must compile");
    assert_eq!(doc.plain_text().split_whitespace().collect::<String>(), "1.HEQEQQ2");
}

#[test]
fn context_occurrence_equation_shrink_selected_query() {
    let world = mock_world(
        r###"#set heading(numbering:"1.")
= H
#show math.equation.where():it=>[EQ]
#context { if counter(heading.where(level:1)).final() == (0,) { [#math.frac([1],[2]) #math.frac([3],[4])] } else { math.frac([1],[2]) } }
#context { let _ = counter(heading.where(level:1)).final(); [Q#query(math.equation).len()] }"###,
    );
    let (result, _) = compile_to_paged_document_full_error(
        &world,
        &world.source,
        false,
        &mut Timings::default(),
    );
    let doc = result.expect("distinct contextual occurrences and aliases must compile");
    assert_eq!(doc.plain_text().split_whitespace().collect::<String>(), "1.HEQQ1");
}

fn physical_page_assertions_compile(program: &str) {
    let world = mock_world(program);
    let (result, warnings) = compile_query_context(&world, &world.source);
    assert!(warnings.is_empty(), "{warnings:?}");
    assert!(result.is_ok(), "{program}\n{result:?}");
}

#[test]
fn physical_page_header_one_page_counter_membership() {
    physical_page_assertions_compile(
        r#"#set page(width:200pt,height:200pt,margin:30pt,header:figure([H],caption:[HC]))
#figure([B],caption:[BC])
#context {
  assert.eq(query(figure).len(), 2)
  assert.eq(counter(figure).final(), (2,))
  assert.eq(query(figure).map(it => counter(figure).at(it.location())), ((1,), (2,)))
}"#,
    );
}

#[test]
fn physical_page_header_repeats_as_distinct_occurrences() {
    physical_page_assertions_compile(
        r#"#set page(width:220pt,height:240pt,margin:60pt,header:[#figure([HEADER],caption:[HC]) <header>])
#figure([BODYONE],caption:[B1])
#pagebreak()
#figure([BODYTWO],caption:[B2])
#context {
  assert.eq(query(figure).len(), 4)
  assert.eq(query(figure).map(it => it.location()).dedup().len(), 4)
  assert.eq(query(figure).map(it => it.location().page()), (1, 1, 2, 2))
  assert.eq(query(<header>).map(it => counter(figure).at(it.location())), ((1,), (3,)))
  assert.eq(counter(figure).final(), (4,))
}"#,
    );
}

#[test]
fn physical_page_footer_actions_follow_body() {
    physical_page_assertions_compile(
        r#"#set page(width:220pt,height:240pt,margin:60pt,footer:[#figure([FOOTER],caption:[FC]) <footer>])
#figure([BODYONE],caption:[B1])
#pagebreak()
#figure([BODYTWO],caption:[B2])
#context {
  assert.eq(query(figure).len(), 4)
  assert.eq(query(<footer>).map(it => counter(figure).at(it.location())), ((2,), (4,)))
  assert.eq(query(<footer>).map(it => it.location().page()), (1, 2))
  assert.eq(counter(figure).final(), (4,))
}"#,
    );
}

#[test]
fn physical_page_context_header_uses_real_pages_and_effective_styles() {
    let world = mock_world(
        r#"#set text(10pt)
#set page(width:220pt,height:240pt,margin:60pt,header:context metadata((here().page(), repr(text.size))))
#set text(20pt)
BODYONE
#pagebreak()
#set text(30pt)
BODYTWO"#,
    );
    let intr = compile_query_context(&world, &world.source)
        .0
        .expect("contextual header");
    let values = intr.query_metadata();
    assert_eq!(values.len(), 2, "{values:?}");
    for (value, page, size) in [(&values[0], 1, "20pt"), (&values[1], 2, "30pt")] {
        let Value::Array(fields) = value else { panic!("{value:?}") };
        assert_eq!(fields.len(), 2);
        assert!(matches!(&fields[0], Value::Int(number) if *number == page));
        assert!(matches!(&fields[1], Value::Str(actual) if actual == size));
    }
}

#[test]
fn physical_page_inner_styles_override_page_environment() {
    let world = mock_world(
        r#"#set page(width:220pt,height:240pt,margin:60pt,header:[#set text(18pt)
#context metadata("H" + repr(text.size))],footer:[#set text(12pt)
#context metadata("F" + repr(text.size))])
#set text(20pt)
BODY"#,
    );
    let intr = compile_query_context(&world, &world.source).0.expect("inner styles");
    let values = intr.query_metadata();
    assert_eq!(values.len(), 2, "{values:?}");
    assert!(matches!(&values[0], Value::Str(value) if value == "H18pt"));
    assert!(matches!(&values[1], Value::Str(value) if value == "F12pt"));
}

#[test]
fn physical_page_overridden_dormant_template_is_inert() {
    physical_page_assertions_compile(
        r#"#set page(width:220pt,height:240pt,margin:60pt,header:[#figure([UNUSED],caption:[UNUSED],supplement:it=>panic("UNEMITTED_HEADER"))])
#set page(header:none)
#figure([BODY],caption:[BC])
#context {
  assert.eq(query(figure).len(), 1)
  assert.eq(counter(figure).final(), (1,))
}"#,
    );
}

#[test]
fn physical_page_repeated_header_reference_reports_ambiguity() {
    let world = mock_world(
        r#"#set page(width:220pt,height:240pt,margin:60pt,header:[#figure([HEADER],caption:[HC]) <header>])
#figure([BODYONE],caption:[B1])
See @header.
#pagebreak()
#figure([BODYTWO],caption:[B2])
See @header."#,
    );
    let errors = compile_query_context(&world, &world.source).0.unwrap_err();
    assert_eq!(errors.len(), 2, "{errors:?}");
    for error in errors {
        assert_eq!(error.described(), "LabelOccursMultiple(header)");
        assert_eq!(error.span.id(), Some(world.source.id()));
    }
}

#[test]
fn physical_page_all_four_slots_share_one_causal_order() {
    physical_page_assertions_compile(
        r#"#set page(width:220pt,height:240pt,margin:60pt,background:[#figure([BACKGROUND],caption:[BGC])],header:[#figure([HEADER],caption:[HC])],footer:[#figure([FOOTER],caption:[FC])],foreground:[#figure([FOREGROUND],caption:[FGC])])
#figure([BODY],caption:[BC])
#context {
  assert.eq(query(figure).len(), 5)
  assert.eq(query(figure).map(it => counter(figure).at(it.location())), ((1,), (2,), (3,), (4,), (5,)))
  assert.eq(counter(figure).final(), (5,))
}"#,
    );
}

#[test]
fn physical_page_reused_noncontext_header_retains_realization_warning() {
    let world = mock_world(
        r#"#show "H": it => {
  let _ = numbering("א", 0)
  [HEADER]
}
#set page(width:220pt,height:240pt,margin:60pt,header:[H])
BODYONE
#pagebreak()
BODYTWO"#,
    );
    let (result, warnings) = compile_query_context(&world, &world.source);
    result.expect("repeated show header must compile");
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert_eq!(warnings[0].described(), "NumeralSystemCannotRepresentZero(hebrew)");
    assert_eq!(warnings[0].span.id(), Some(world.source.id()));
}

#[test]
fn physical_page_header_warning_survives_realization_error() {
    let world = mock_world(
        r#"#show "H": it => {
  let _ = numbering("א", 0)
  panic("RUNNING_FAILURE")
}
#set page(width:220pt,height:240pt,margin:60pt,header:[H])
BODY"#,
    );
    let (result, warnings) = compile_query_context(&world, &world.source);
    let errors = result.expect_err("actual requested header must preserve its panic");
    assert!(
        errors
            .iter()
            .any(|error| error.described().contains("RUNNING_FAILURE")),
        "{errors:?}"
    );
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert_eq!(warnings[0].described(), "NumeralSystemCannotRepresentZero(hebrew)");
    assert_eq!(warnings[0].span.id(), Some(world.source.id()));
}

fn physical_page_assert_deferred_route(insertion: &str) {
    physical_page_assertions_compile(&format!(
        r#"#set page(width:280pt,height:320pt,margin:60pt,header:[#figure([HEADER],caption:[HC]) <header>])
#figure([FIRST],caption:[C1]) <first>
{insertion}
#figure([SECOND],caption:[C2]) <second>
#context {{
  assert.eq(query(figure).len(), 4)
  assert.eq(query(figure).map(it=>it.location()).dedup().len(), 4)
  assert.eq(query(<header>).map(it=>counter(figure).at(it.location())), ((1,),))
  assert.eq(query(<first>).map(it=>counter(figure).at(it.location())), ((2,),))
  assert.eq(query(<deferred>).map(it=>counter(figure).at(it.location())), ((3,),))
  assert.eq(query(<second>).map(it=>counter(figure).at(it.location())), ((4,),))
  assert.eq(counter(figure).final(), (4,))
}}"#
    ));
}

#[test]
fn physical_page_footnote_facts_follow_source_causal_order() {
    physical_page_assert_deferred_route(
        "ANCHOR#footnote[#figure([NOTE],caption:[NC]) <deferred>]",
    );
}

#[test]
fn physical_page_top_float_facts_follow_source_causal_order() {
    physical_page_assert_deferred_route(
        "#place(top,float:true)[#figure([FLOAT],caption:[FC]) <deferred>]",
    );
}

#[test]
fn physical_page_bottom_float_facts_follow_source_causal_order() {
    physical_page_assert_deferred_route(
        "#place(bottom,float:true)[#figure([FLOAT],caption:[FC]) <deferred>]",
    );
}

#[test]
fn physical_page_hidden_facts_preserve_membership() {
    physical_page_assert_deferred_route(
        "#hide[#figure([HIDDEN],caption:[DC]) <deferred>]",
    );
}

#[test]
fn physical_page_cells_and_columns_preserve_source_routes() {
    for body in [
        "#grid(columns:1,[#figure([FIRST],caption:[C1]) <first>],[#figure([SECOND],caption:[C2]) <second>])",
        "#table(columns:1,[#figure([FIRST],caption:[C1]) <first>],[#figure([SECOND],caption:[C2]) <second>])",
        "#set page(columns:2)\n#figure([FIRST],caption:[C1]) <first>\n#colbreak()\n#figure([SECOND],caption:[C2]) <second>",
    ] {
        physical_page_assertions_compile(&format!(
            r#"#set page(width:280pt,height:320pt,margin:60pt,header:[#figure([HEADER],caption:[HC]) <header>])
{body}
#context {{
  assert.eq(query(figure).len(), 3)
  assert.eq(query(figure).map(it=>it.location()).dedup().len(), 3)
  assert.eq(query(<header>).map(it=>counter(figure).at(it.location())), ((1,),))
  assert.eq(query(<first>).map(it=>counter(figure).at(it.location())), ((2,),))
  assert.eq(query(<second>).map(it=>counter(figure).at(it.location())), ((3,),))
  assert.eq(counter(figure).final(), (3,))
}}"#
        ));
    }
}

#[test]
fn physical_page_prepared_header_show_alias_keeps_one_member_per_insertion() {
    physical_page_assertions_compile(
        r#"#show figure.where():it=>[#it#it]
#set page(width:280pt,height:320pt,margin:60pt,header:[#figure([HEADER],caption:[HC]) <header>])
#figure([FIRST],caption:[C1]) <first>
#pagebreak()
#figure([SECOND],caption:[C2]) <second>
#context {
  assert.eq(query(figure).len(), 4)
  assert.eq(query(figure).map(it=>it.location()).dedup().len(), 4)
  assert.eq(query(<header>).map(it=>counter(figure).at(it.location())), ((1,), (3,)))
  assert.eq(query(<first>).map(it=>counter(figure).at(it.location())), ((2,),))
  assert.eq(query(<second>).map(it=>counter(figure).at(it.location())), ((4,),))
  assert.eq(counter(figure).final(), (4,))
}"#,
    );
}

fn physical_page_compile_bundle(source: &str) -> Vec<BundleFile> {
    use typst_core::entities::compiler_features::{Feature, Features};
    let world = mock_world(source);
    let mut features = Features::empty();
    features.enable(Feature::Bundle);
    features.enable(Feature::Html);
    compile_to_bundle_files(
        &world,
        &world.source,
        BundleCompileOptions {
            full_error: false,
            features,
            document_id: None,
            pdf_stream_mode: StreamMode::Verbose,
            pdf_serialization: PdfSerializationMode::Compact,
            pdf_tagged_override: None,
            pdf_pages_override: None,
            pdf_standard_override: None,
            png_ppi_override: None,
            html_serialization: crate::export::HtmlSerializationMode::Crystalline,
            pretty_override: None,
        },
    )
    .0
    .expect("complete global physical Bundle generation")
}

#[test]
fn physical_page_bundle_uses_global_index_and_skips_html_template() {
    let files = physical_page_compile_bundle(
        r#"#document("first.pdf")[
#set page(width:220pt,height:240pt,margin:60pt,header:[#figure([H1],caption:[HC1]) <header>])
#figure([B1],caption:[BC1])
#context {
  assert.eq(query(figure).len(), 4)
  assert.eq(query(<header>).map(it=>counter(figure).at(it.location())), ((1,), (3,)))
  assert.eq(counter(figure).final(), (4,))
}]
#document("ignored.html")[
#set page(header:context panic("HTML_HEADER_MUST_STAY_DORMANT"))
HTML]
#document("last.pdf")[
#set page(width:220pt,height:240pt,margin:60pt,header:[#figure([H2],caption:[HC2]) <header>])
#figure([B2],caption:[BC2])
#context {
  assert.eq(query(figure).len(), 4)
  assert.eq(counter(figure).final(), (4,))
}]"#,
    );
    assert_eq!(
        files.iter().map(|file| file.path.as_str()).collect::<Vec<_>>(),
        ["first.pdf", "ignored.html", "last.pdf"]
    );
    assert!(!files[0].is_html_document);
    assert!(files[1].is_html_document);
    assert!(!files[2].is_html_document);
}

#[test]
fn physical_page_bundle_context_keeps_effective_style_and_page_scope() {
    let files = physical_page_compile_bundle(
        r#"#document("first.pdf")[
#set page(width:220pt,height:240pt,margin:60pt,header:context metadata((target(),repr(text.size),counter(page).get())))
#set text(20pt)
FIRST]
#document("bridge.html")[BRIDGE]
#document("last.pdf")[
#set page(width:220pt,height:240pt,margin:60pt,header:context metadata((target(),repr(text.size),counter(page).get())))
#set text(30pt)
LAST
#context assert.eq(query(metadata).map(it=>it.value), (("paged","20pt",(1,)), ("paged","30pt",(1,))))]"#,
    );
    assert_eq!(files.len(), 3);
    assert!(files[1].is_html_document);
}

#[test]
fn physical_page_partial_body_styles_do_not_replace_page_environment() {
    for (body, expected) in [
        ("BODY #text(size:10pt)[LOCAL]\n", "20pt"),
        ("#block[#set text(10pt)\nLOCAL]\n", "20pt"),
        ("BEFORE #text(size:10pt)[LOCAL] AFTER\n", "20pt"),
        ("#set text(30pt)\nBODY\n", "30pt"),
    ] {
        let world = mock_world(&format!(
            "#set text(20pt)\n#set page(width:280pt,height:320pt,margin:60pt,header:context metadata(repr(text.size)))\n{body}"
        ));
        let (result, warnings) = compile_query_context(&world, &world.source);
        assert!(warnings.is_empty(), "{body}: {warnings:?}");
        let intr = result.expect("page style probe must compile");
        let values = intr.query_metadata();
        assert_eq!(values.len(), 1, "{body}: {values:?}");
        assert!(
            matches!(&values[0], Value::Str(value) if value == expected),
            "{body}: {values:?}"
        );
    }
}

#[test]
fn physical_page_body_query_with_contextual_header_retains_descendants() {
    physical_page_assertions_compile(
        r#"#set page(width:220pt,height:240pt,margin:60pt,header:context [#figure([HEADER],caption:[HC]) <header>])
#figure([BODY],caption:[BC])
#context {
  assert.eq(query(figure).len(), 2)
  assert.eq(query(figure).map(it=>it.location()).dedup().len(), 2)
  assert.eq(query(figure).map(it=>counter(figure).at(it.location())), ((1,), (2,)))
  assert.eq(counter(figure).final(), (2,))
  metadata((query(figure).len(),counter(figure).final()))
}
"#,
    );
}

#[test]
fn physical_page_changed_running_membership_updates_final_paint() {
    let world = mock_world(
        r#"#set page(width:280pt,height:320pt,margin:60pt,header:context {
  if counter(heading).final().first() > 0 {
    figure([HEADER],caption:[HC])
  }
})
#set heading(numbering:"1.")
= ROOT
#figure([BODY],caption:[BC])
"#,
    );
    let (result, warnings) = compile_to_paged_document_full_error(
        &world,
        &world.source,
        false,
        &mut Timings::default(),
    );
    assert!(warnings.is_empty(), "{warnings:?}");
    let document = result.expect("changed running contribution must compile");
    let text: String = document
        .pages
        .iter()
        .flat_map(|page| {
            [
                frame_items_text(&page.background),
                frame_items_text(&page.items),
                frame_items_text(&page.foreground),
            ]
        })
        .collect();
    let compact: String = text.split_whitespace().collect();
    assert!(compact.contains("Figure1:HC"), "{text}");
    assert!(compact.contains("Figure2:BC"), "{text}");
}

#[test]
fn physical_page_existing_outline_phase_preserves_body_facts() {
    for child in [
        r#"#metadata("borrowed") <borrowed>"#,
        r#"#figure([INNER],caption:none) <borrowed>"#,
    ] {
        for prepared_entry in [false, true] {
            let setup = if prepared_entry {
                "#show outline.entry: it=>it.body()\n"
            } else {
                "#outline()\n"
            };
            let entry = if prepared_entry {
                "#context outline.entry(1,query(heading).first())\n"
            } else {
                ""
            };
            let program = format!(
                "#set page(width:320pt,height:420pt,margin:50pt,header:[RUNNING])\n{setup}#heading([HEADING {child}])\n{entry}#context {{\n assert.eq(query(heading).filter(it=>it.outlined).len(),1)\n assert(query(<borrowed>).len()>0)\n}}\n"
            );
            physical_page_assertions_compile(&program);
        }
    }
}

#[test]
fn physical_page_outline_generated_context_retains_actual_environment() {
    physical_page_assertions_compile(
        r#"#set text(size:20pt)
#let deferred = context { metadata(text.size) }
#show outline.entry: it=>[#deferred #it.body()]
#set page(width:320pt,height:420pt,margin:50pt,header:[RUNNING])
#outline(title:none)
= HEADING
#context { assert.eq(query(metadata).map(it=>it.value), (20pt,)) }
"#,
    );
}

fn physical_page_assert_deferred_crosspage(
    program: &str,
    expected_pages: [i64; 5],
    second_header_state: i64,
    second_page: i64,
    second_state: i64,
    expected_first_note_text: Option<&str>,
) {
    let world = mock_world(program);
    let (result, warnings) =
        compile_to_paged_document_full_error_and_features_with_introspector(
            &world,
            &world.source,
            false,
            typst_core::entities::compiler_features::Features::default(),
            &mut Timings::default(),
        );
    assert!(warnings.is_empty(), "{warnings:?}");
    let compiled = result.unwrap_or_else(|errors| {
        panic!("deferred cross-page observations must compile: {program}\n{errors:?}")
    });
    assert_eq!(compiled.document.pages.len(), 2);
    let values = compiled.introspector.query_metadata();
    assert_eq!(values.len(), 1, "{values:?}");
    let Value::Dict(fields) = &values[0] else { panic!("{:?}", values[0]) };
    let integers =
        |values: &[i64]| Value::Array(values.iter().copied().map(Value::Int).collect());
    let snapshot = |page, state| Value::Array(vec![Value::Int(page), integers(&[state])]);
    let expected = [
        ("count", Value::Int(5)),
        ("unique", Value::Int(5)),
        ("pages", integers(&expected_pages)),
        ("states", Value::Array((1..=5).map(|state| integers(&[state])).collect())),
        ("final", integers(&[5])),
        ("header", Value::Array(vec![snapshot(1, 1), snapshot(2, second_header_state)])),
        ("first", Value::Array(vec![snapshot(1, 2)])),
        ("second", Value::Array(vec![snapshot(second_page, second_state)])),
        ("deferred", Value::Array(vec![snapshot(2, 3)])),
    ];
    assert_eq!(fields.len(), expected.len(), "{fields:?}");
    let visible_pages: Vec<_> = compiled
        .document
        .pages
        .iter()
        .map(|page| {
            [
                frame_items_text(&page.background),
                frame_items_text(&page.items),
                frame_items_text(&page.foreground),
            ]
            .concat()
        })
        .collect();
    for (key, value) in expected {
        assert_eq!(
            fields.get(key),
            Some(&value),
            "{key}: {fields:?}; visible_pages: {visible_pages:?}"
        );
    }
    if let Some(expected_note_text) = expected_first_note_text {
        let page_text = |index: usize| {
            let page = &compiled.document.pages[index];
            [
                frame_items_text(&page.background),
                frame_items_text(&page.items),
                frame_items_text(&page.foreground),
            ]
            .concat()
            .split_whitespace()
            .collect::<String>()
        };
        let first_page = page_text(0);
        let second_page = page_text(1);
        assert!(first_page.contains("FIRST"), "{first_page}");
        assert!(first_page.contains(expected_note_text), "{first_page}");
        assert!(!first_page.contains("SECOND"), "{first_page}");
        assert!(!first_page.contains("Figure3:NC"), "{first_page}");
        assert!(second_page.contains("SECOND"), "{second_page}");
        assert!(second_page.contains("Figure5:C2"), "{second_page}");
        assert!(second_page.contains("Figure3:NC"), "{second_page}");
    }
}

#[test]
fn physical_page_deferred_note_causes_next_body_page() {
    physical_page_assert_deferred_crosspage(
        r###"#set page(width:280pt,height:320pt,margin:60pt,header:[#figure([HEADER],caption:[HC]) <header>])
#figure([FIRST],caption:[C1]) <first>
ANCHOR#footnote[#block(height:110pt)[NOTE TEXT] #figure([NOTE],caption:[NC]) <deferred>]
#figure([SECOND],caption:[C2]) <second>

#context [#metadata((
 count: query(figure).len(),
 unique: query(figure).map(it=>it.location()).dedup().len(),
 pages: query(figure).map(it=>it.location().page()),
 states: query(figure).map(it=>counter(figure).at(it.location())),
 final: counter(figure).final(),
 header: query(<header>).map(it=>(it.location().page(),counter(figure).at(it.location()))),
 first: query(<first>).map(it=>(it.location().page(),counter(figure).at(it.location()))),
 second: query(<second>).map(it=>(it.location().page(),counter(figure).at(it.location()))),
 deferred: query(<deferred>).map(it=>(it.location().page(),counter(figure).at(it.location()))),
)) <probe>]
"###,
        [1, 1, 2, 2, 2],
        4,
        2,
        5,
        Some("NOTETEXT"),
    );
}

#[test]
fn physical_page_deferred_note_child_on_later_page() {
    physical_page_assert_deferred_crosspage(
        r###"#set page(width:280pt,height:320pt,margin:60pt,header:[#figure([HEADER],caption:[HC]) <header>])
#figure([FIRST],caption:[C1]) <first>
ANCHOR#footnote[START #v(180pt) #figure([NOTE],caption:[NC]) <deferred>]
#figure([SECOND],caption:[C2]) <second>

#context [#metadata((
 count: query(figure).len(),
 unique: query(figure).map(it=>it.location()).dedup().len(),
 pages: query(figure).map(it=>it.location().page()),
 states: query(figure).map(it=>counter(figure).at(it.location())),
 final: counter(figure).final(),
 header: query(<header>).map(it=>(it.location().page(),counter(figure).at(it.location()))),
 first: query(<first>).map(it=>(it.location().page(),counter(figure).at(it.location()))),
 second: query(<second>).map(it=>(it.location().page(),counter(figure).at(it.location()))),
 deferred: query(<deferred>).map(it=>(it.location().page(),counter(figure).at(it.location()))),
)) <probe>]
"###,
        [1, 1, 2, 2, 2],
        4,
        2,
        5,
        Some("START"),
    );
}

#[test]
fn physical_page_deferred_top_place_float_next_page() {
    physical_page_assert_deferred_crosspage(
        r###"#set page(width:280pt,height:320pt,margin:60pt,header:[#figure([HEADER],caption:[HC]) <header>])
#figure(block(height:120pt)[FIRST],caption:[C1]) <first>
#place(top,float:true)[#figure(block(height:100pt)[FLOAT],caption:[FC]) <deferred>]
#figure([SECOND],caption:[C2]) <second>

#context [#metadata((
 count: query(figure).len(),
 unique: query(figure).map(it=>it.location()).dedup().len(),
 pages: query(figure).map(it=>it.location().page()),
 states: query(figure).map(it=>counter(figure).at(it.location())),
 final: counter(figure).final(),
 header: query(<header>).map(it=>(it.location().page(),counter(figure).at(it.location()))),
 first: query(<first>).map(it=>(it.location().page(),counter(figure).at(it.location()))),
 second: query(<second>).map(it=>(it.location().page(),counter(figure).at(it.location()))),
 deferred: query(<deferred>).map(it=>(it.location().page(),counter(figure).at(it.location()))),
)) <probe>]
"###,
        [1, 1, 2, 1, 2],
        5,
        1,
        4,
        None,
    );
}

#[test]
fn physical_page_deferred_bottom_place_float_next_page() {
    physical_page_assert_deferred_crosspage(
        r###"#set page(width:280pt,height:320pt,margin:60pt,header:[#figure([HEADER],caption:[HC]) <header>])
#figure(block(height:120pt)[FIRST],caption:[C1]) <first>
#place(bottom,float:true)[#figure(block(height:100pt)[FLOAT],caption:[FC]) <deferred>]
#figure([SECOND],caption:[C2]) <second>

#context [#metadata((
 count: query(figure).len(),
 unique: query(figure).map(it=>it.location()).dedup().len(),
 pages: query(figure).map(it=>it.location().page()),
 states: query(figure).map(it=>counter(figure).at(it.location())),
 final: counter(figure).final(),
 header: query(<header>).map(it=>(it.location().page(),counter(figure).at(it.location()))),
 first: query(<first>).map(it=>(it.location().page(),counter(figure).at(it.location()))),
 second: query(<second>).map(it=>(it.location().page(),counter(figure).at(it.location()))),
 deferred: query(<deferred>).map(it=>(it.location().page(),counter(figure).at(it.location()))),
)) <probe>]
"###,
        [1, 1, 2, 1, 2],
        5,
        1,
        4,
        None,
    );
}

// Source-qualified integrated acceptance for the approved Repeat physical channel.
fn ordinary_repeat_zero_copy_pipeline_source(header: bool, position: bool) {
    let original = r###"#set page(width:240pt,height:auto,margin:8pt)
#set text(font:"DejaVu Sans",size:11pt)
#let s=state("acceptance-repeat-source",0)
#let c=counter("acceptance-repeat-source")
BEFORE#box(width:80pt,height:16pt)[#repeat([#s.update(n=>n+1)#c.step()X#metadata("source") <acceptance-repeat-source>],gap:-100pt,justify:false)]TAIL
#context [STATE#s.final() COUNTER#c.final().first() LABELS#query(<acceptance-repeat-source>).len()]
"###;
    let original = if position {
        original.replace(
            "#context [STATE#s.final() COUNTER#c.final().first() LABELS#query(<acceptance-repeat-source>).len()]",
            "#context { let p=here().position(); [STATE#s.final() COUNTER#c.final().first() LABELS#query(<acceptance-repeat-source>).len() PAGE#here().page() POSPAGE#p.page POSX#p.x POSY#p.y] }",
        )
    } else {
        original.to_owned()
    };
    let program = if header {
        original.replacen(
            "height:auto,margin:8pt)",
            "height:auto,margin:8pt,header:[])",
            1,
        )
    } else {
        original.to_owned()
    };
    let bytes = include_bytes!("../../fixtures/fonts/DejaVuSans.ttf");
    let world =
        crate::world::SystemWorld::for_stdin(std::env::temp_dir(), program.clone())
            .with_fonts(vec![crate::fonts::FontSlot::new_embedded(
                "<DejaVu Sans source-qualified fixture>".into(),
                bytes.to_vec(),
            )]);
    let source = world.source(world.main()).expect("actual stdin source");
    let (result, warnings) =
        compile_to_paged_document_full_error_and_features_with_introspector(
            &world,
            &source,
            false,
            typst_core::entities::compiler_features::Features::default(),
            &mut Timings::default(),
        );
    assert!(warnings.is_empty(), "unexpected warnings, header={header}: {warnings:?}");
    let compiled = result.unwrap_or_else(|errors| {
        panic!("actual source must compile, header={header}: {errors:?}")
    });
    assert_eq!(compiled.document.pages.len(), 1);
    let text: String = compiled
        .document
        .pages
        .iter()
        .map(|page| frame_items_text(&page.items))
        .collect::<String>()
        .chars()
        .filter(|ch| !ch.is_whitespace())
        .collect();
    for expected in ["STATE0", "COUNTER0", "LABELS0"] {
        assert!(text.contains(expected), "header={header}, missing {expected}: {text}");
    }
    if position {
        for expected in ["PAGE1", "POSPAGE1", "POSX158.33pt", "POSY16.36pt"] {
            assert!(
                text.contains(expected),
                "header={header}, missing {expected}: {text}"
            );
        }
    }
    assert_eq!(text.matches("BEFORE").count(), 1);
    assert_eq!(text.matches("TAIL").count(), 1);
    let piece_observation = if position {
        assert_eq!(text.matches("POSX").count(), 1);
        text.replace("POSX", "")
    } else {
        text.clone()
    };
    assert!(!piece_observation.contains('X'), "no actual Repeat copy exists: {text}");
    assert!(compiled.introspector.query_metadata().is_empty());
    assert_eq!(
        compiled.introspector.label_count(&typst_core::entities::label::Label(
            "acceptance-repeat-source".into()
        )),
        0
    );
}

#[test]
fn ordinary_repeat_zero_copy_pipeline_without_running_marginal() {
    ordinary_repeat_zero_copy_pipeline_source(false, false);
}

#[test]
fn ordinary_repeat_zero_copy_pipeline_with_empty_header() {
    ordinary_repeat_zero_copy_pipeline_source(true, false);
}

#[test]
fn ordinary_repeat_zero_copy_pipeline_position_without_running_marginal() {
    ordinary_repeat_zero_copy_pipeline_source(false, true);
}

#[test]
fn ordinary_repeat_zero_copy_pipeline_position_with_empty_header() {
    ordinary_repeat_zero_copy_pipeline_source(true, true);
}

#[test]
fn finite_rollback_observes_complete_settled_pages() {
    let program = r###"#set page(width:180pt,height:72pt,margin:8pt)
#set text(font:"DejaVu Sans",size:11pt)
BEFORE

#box(width:1fr,height:40pt)[LEFT#h(1fr)RIGHT]TAIL
"###;
    let world =
        crate::world::SystemWorld::for_stdin(std::env::temp_dir(), program.to_owned())
            .with_fonts(vec![crate::fonts::FontSlot::new_embedded(
                "<DejaVu Sans complete-page parity fixture>".into(),
                include_bytes!("../../fixtures/fonts/DejaVuSans.ttf").to_vec(),
            )]);
    let source = world.source(world.main()).expect("actual stdin source");
    let (result, warnings) = compile_to_paged_document_full_error(
        &world,
        &source,
        false,
        &mut Timings::default(),
    );
    assert!(warnings.is_empty(), "unexpected warnings: {warnings:?}");
    let document = result.expect("the immutable finite-page source must compile");
    assert_eq!(document.pages.len(), 2);
    let text: Vec<String> = document
        .pages
        .iter()
        .map(|page| frame_items_text(&page.items).split_whitespace().collect())
        .collect();
    assert_eq!(text, ["BEFORE", "LEFTRIGHTTAIL"]);
    let fonts = resolve_export_fonts(&document, &world).expect("actual bound fonts");
    assert!(!fonts.is_empty(), "the declared DejaVu font must be bound");
    for (index, page) in document.pages.iter().enumerate() {
        let destinations = svg_destination_context_for_page(&document, index + 1);
        let glyph_fonts = svg_glyph_font_context_for_page(page, &world);
        let svg = export_svg_with_fonts_and_contexts(
            page,
            &crate::export::SvgOptions::default(),
            &fonts,
            &destinations,
            &glyph_fonts,
        );
        assert!(svg.starts_with("<svg"), "all pages must have actual SVG output");
        println!("TEKT_FINITE_SVG_PAGE\t{}\t{}", index + 1, svg);
    }
}

fn remaining_html_compile(
    source: &str,
) -> (Result<String, Vec<SourceDiagnostic>>, Vec<SourceDiagnostic>, Source) {
    use typst_core::entities::compiler_features::{Feature, Features};
    let world = crate::world::SystemWorld::for_stdin(std::env::temp_dir(), source.into())
        .with_fonts(vec![crate::fonts::FontSlot::new_embedded(
            "<HTML page-rule regression DejaVu>".into(),
            include_bytes!("../../fixtures/fonts/DejaVuSans.ttf").to_vec(),
        )]);
    let source = world.source(world.main()).unwrap();
    let mut features = Features::empty();
    features.enable(Feature::Html);
    let (result, warnings) = compile_to_html_string_with_features_and_serialization(
        &world,
        &source,
        features,
        crate::export::HtmlSerializationMode::Crystalline,
    );
    (result, warnings, source)
}

#[test]
fn remaining_html_figure_show_products_preserve_block_morphology() {
    let text = "#set figure(kind:raw)\n#show figure:it=>repr(it.kind)\n#figure(table([A]))\n#figure(table([A]),kind:auto)\n";
    let (result, warnings, _) = remaining_html_compile(text);
    let html = result.expect("both measured Figure kind replacements compile");
    assert!(html.ends_with("<body><p>raw</p><p>table</p></body></html>"), "{html}");
    assert!(warnings.is_empty(), "unexpected pipeline diagnostic: {warnings:?}");
}

#[test]
fn remaining_html_suppressed_nonfigure_products_keep_empty_body() {
    let (result, warnings, _) =
        remaining_html_compile("#show heading: none\n#heading[A]#heading[B]");
    let html = result.expect("suppressed Heading products compile");
    assert!(html.ends_with("<body></body></html>"), "{html}");
    assert!(warnings.is_empty(), "unexpected pipeline diagnostic: {warnings:?}");
}

#[test]
fn remaining_html_suppressed_figure_product_keeps_surrounding_paragraphs() {
    let (result, warnings, _) =
        remaining_html_compile("#show figure: none\nA#figure[X]B");
    let html = result.expect("suppressed Figure product compiles");
    assert!(html.ends_with("<body><p>A</p><p>B</p></body></html>"), "{html}");
    assert!(warnings.is_empty(), "unexpected pipeline diagnostic: {warnings:?}");
}

#[test]
fn remaining_html_page_warning_keeps_true_source_and_dormant_template() {
    for text in [
        "#set page(width:240pt,header:context panic(\"DORMANT\"))\nHTML\n",
        "#let p=page\n#set p(width:240pt,header:context panic(\"DORMANT\"))\nHTML\n",
        "#set page(width:240pt)\n",
    ] {
        let (result, warnings, source) = remaining_html_compile(text);
        let html = result.unwrap_or_else(|e| panic!("{text}: {e:?}"));
        if text.contains("HTML") {
            assert!(html.contains("<p>HTML</p>"), "{html}");
        }
        let page: Vec<_> = warnings
            .iter()
            .filter(|w| w.described() == "PageSetRuleIgnoredInHtml")
            .collect();
        assert_eq!(page.len(), 1, "{text}: {warnings:?}");
        let start = text.find("set ").unwrap();
        let end = text[start..].find('\n').map(|n| start + n).unwrap_or(text.len());
        assert_eq!(source.span_byte_range(page[0].span), Some(start..end));
        assert!(page[0].described_hints().is_empty());
        assert!(
            !warnings.iter().any(|w| w.described().contains("ainda não suportado")),
            "{warnings:?}"
        );
    }
}

#[test]
fn remaining_html_page_false_and_uninserted_remain_inert() {
    for text in [
        "#set page(width:240pt) if false\nHTML\n",
        "#let c=[#set page(width:240pt)\nDORMANT]\nHTML\n",
    ] {
        let (result, warnings, _) = remaining_html_compile(text);
        assert!(result.unwrap().contains("<p>HTML</p>"));
        assert!(
            !warnings.iter().any(|w| w.described().contains("page set rule")),
            "{warnings:?}"
        );
    }
}

fn remaining_html_page_container_error(text: &str) {
    let (result, warnings, source) = remaining_html_compile(text);
    let errors =
        result.expect_err("a reached page setting inside a container must be refused");
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert_eq!(errors[0].described(), "PageConfigInContainer");
    let start = text.find("set page(").unwrap();
    let end = text[start..].find('\n').map(|n| start + n).unwrap();
    assert_eq!(source.span_byte_range(errors[0].span), Some(start..end));
    assert!(
        !warnings.iter().any(|w| w.described().contains("page set rule")),
        "{warnings:?}"
    );
}

#[test]
fn remaining_html_page_nested_content_is_refused() {
    remaining_html_page_container_error("#[#set page(width:240pt)\nINNER]OUTER\n");
}

#[test]
fn remaining_html_page_frame_content_is_refused() {
    remaining_html_page_container_error(
        "#html.frame[#set page(width:80pt,height:auto,margin:0pt)\nFRAME]\nHTML\n",
    );
}

#[test]
fn remaining_html_reused_heading_warning_keeps_first_source_once() {
    let text = "#let deep=heading(level:6)[DEEP]\n#deep\n#deep\n";
    let (result, warnings, source) = remaining_html_compile(text);
    let html = result.expect("reusing a heading remains valid HTML");
    assert_eq!(
        html.matches("<div role=\"heading\" aria-level=\"7\">DEEP</div>")
            .count(),
        2
    );
    let headings: Vec<_> = warnings
        .iter()
        .filter(|w| w.described().starts_with("HeadingTransformedToDiv(6"))
        .collect();
    assert_eq!(headings.len(), 1, "same source occurrence warns once: {warnings:?}");
    let start = text.find("heading(").unwrap();
    assert_eq!(
        source.span_byte_range(headings[0].span),
        Some(start..start + "heading(level:6)[DEEP]".len())
    );
    assert_eq!(headings[0].described(), "HeadingTransformedToDiv(6, 7)");
    assert_eq!(headings[0].described_hints().len(), 2);
    assert_eq!(headings[0].described_hints()[0], "HtmlOnlySupportsH1ToH6(7)");
    assert_eq!(headings[0].described_hints()[1], "RestructureDeepHeadings");
}

#[test]
fn remaining_html_distinct_heading_warnings_preserve_causal_page_order() {
    let text =
        "#heading(level:6)[FIRST]\n#set page(width:240pt)\n#heading(level:6)[SECOND]\n";
    let (result, warnings, source) = remaining_html_compile(text);
    let html = result.expect("independent headings remain valid HTML");
    assert!(html.contains("<div role=\"heading\" aria-level=\"7\">FIRST</div><div role=\"heading\" aria-level=\"7\">SECOND</div>"), "{html}");
    let relevant: Vec<_> = warnings
        .iter()
        .filter(|w| {
            w.described().starts_with("HeadingTransformedToDiv(6")
                || w.described() == "PageSetRuleIgnoredInHtml"
        })
        .collect();
    assert_eq!(
        relevant.len(),
        3,
        "independent source occurrences both warn: {warnings:?}"
    );
    for (warning, spelling) in relevant.iter().zip([
        "heading(level:6)[FIRST]",
        "set page(width:240pt)",
        "heading(level:6)[SECOND]",
    ]) {
        let start = text.find(spelling).unwrap();
        assert_eq!(
            source.span_byte_range(warning.span),
            Some(start..start + spelling.len())
        );
    }
    assert!(relevant[0].described().starts_with("HeadingTransformedToDiv(6"));
    assert_eq!(relevant[1].described(), "PageSetRuleIgnoredInHtml");
    assert!(relevant[2].described().starts_with("HeadingTransformedToDiv(6"));
    assert_ne!(relevant[0].span, relevant[2].span);
    assert_eq!(relevant[0].described_hints(), relevant[2].described_hints());
}

#[test]
fn remaining_html_page_only_body_is_empty_with_original_warning() {
    for (text, count) in [("#set page(width:240pt)\n", 1), ("#set page()\n", 0)] {
        let (result, warnings, _) = remaining_html_compile(text);
        let html = result.expect("page-only source is valid semantic HTML");
        assert!(
            html.ends_with("<body></body></html>"),
            "page setting has no visual paragraph: {html}"
        );
        assert_eq!(
            warnings
                .iter()
                .filter(|w| w.described() == "PageSetRuleIgnoredInHtml")
                .count(),
            count
        );
    }
}

#[test]
fn stack_context_origins_follow_physical_child_pages() {
    let world = mock_world(
        r#"#set page(width:400pt,height:400pt,margin:5pt)
#stack(spacing:0pt,..range(20).map(i=>context [#metadata((i,here().page(),here()))<stack-item>#rect(width:30pt,height:20pt)]))"#,
    );
    let (result, warnings) =
        compile_to_paged_document_full_error_and_features_with_introspector(
            &world,
            &world.source,
            false,
            typst_core::entities::compiler_features::Features::default(),
            &mut Timings::default(),
        );
    assert!(warnings.is_empty(), "{warnings:?}");
    let compiled = result.unwrap();
    assert_eq!(compiled.document.pages.len(), 2);
    let intr = compiled.introspector;
    let values = intr.query_metadata();
    eprintln!("contexts={:?} metadata={:?}", intr.context_block_locations, values);
    for location in intr.context_block_locations.values() {
        eprintln!("context {location:?}: {:?}", intr.positions.position_of(*location));
    }
    assert_eq!(values.len(), 20);
    for (index, value) in values.iter().enumerate() {
        let Value::Array(fields) = value else { panic!("{value:?}") };
        assert_eq!(fields[0], Value::Int(index as i64));
        let expected = if index < 19 { 1 } else { 2 };
        let Value::Location(location) = fields[2] else { panic!("{fields:?}") };
        assert_eq!(
            intr.positions.position_of(location).unwrap().page.get(),
            expected,
            "index{index} location{location:?}"
        );
        assert_eq!(fields[1], Value::Int(expected as i64), "index{index}");
    }
}

#[test]
fn issue8894_stroke_thickness_resolves_at_each_font_occurrence() {
    use typst_core::entities::{geometry::LineCap, layout_types::FrameItem};
    fn collect(items: &[FrameItem], strokes: &mut Vec<(f64, LineCap)>) {
        for item in items {
            match item {
                FrameItem::Shape { stroke: Some(stroke), .. } => {
                    strokes.push((stroke.thickness, stroke.cap))
                }
                FrameItem::Group { items, .. }
                | FrameItem::Link { items, .. }
                | FrameItem::Semantic { items, .. }
                | FrameItem::TextReplacement { items, .. } => collect(items, strokes),
                FrameItem::Shape { stroke: None, .. }
                | FrameItem::TextSeparator { .. }
                | FrameItem::Text { .. }
                | FrameItem::TextShaped { .. }
                | FrameItem::Line { .. }
                | FrameItem::Glyph { .. }
                | FrameItem::Image { .. } => {}
            }
        }
    }
    for (thickness, expected) in
        [("10em", [110.0, 200.0]), ("3pt + 2em", [25.0, 43.0]), ("110pt", [110.0, 110.0])]
    {
        for dictionary in [true, false] {
            let stroke = if dictionary {
                format!("(paint: red, thickness: {thickness}, cap: \"round\")")
            } else {
                thickness.into()
            };
            let source = format!("#let s = {stroke}\n#text(size: 11pt)[#curve(stroke: s, curve.move((20pt,20pt)), curve.line((20pt,20pt)))]\n#text(size: 20pt)[#curve(stroke: s, curve.move((20pt,20pt)), curve.line((40pt,20pt)))]");
            let world = mock_world(&source);
            let mut timings = Timings::default();
            let (result, _) = compile_to_paged_document_full_error(
                &world,
                &world.source,
                false,
                &mut timings,
            );
            let doc = result.expect("valid stroke fixture");
            let mut observed = Vec::new();
            for page in &doc.pages {
                collect(&page.items, &mut observed);
            }
            assert_eq!(observed.len(), 2, "{source}");
            for ((width, cap), expected) in observed.into_iter().zip(expected) {
                assert!(
                    (width - expected).abs() < 1e-9,
                    "thickness {width} != {expected}: {source}"
                );
                assert_eq!(cap, if dictionary { LineCap::Round } else { LineCap::Butt });
            }
        }
    }
}

#[test]
fn issue8583_rectangle_keeps_relative_corners_and_side_strokes() {
    use typst_core::entities::{
        frame_paint::FramePaint,
        geometry::ShapeKind,
        layout_types::{Color, FrameItem},
    };
    fn color_is(c: &Color, wanted: [u8; 3]) -> bool {
        let (r, g, b, a) = c.to_rgba_f32();
        a > 0.0
            && [
                (r * 255.0).round() as u8,
                (g * 255.0).round() as u8,
                (b * 255.0).round() as u8,
            ] == wanted
    }
    fn shapes(items: &[FrameItem], out: &mut Vec<FrameItem>) {
        for item in items {
            match item {
                FrameItem::Shape { .. } => out.push(item.clone()),
                FrameItem::Group { items, .. }
                | FrameItem::Link { items, .. }
                | FrameItem::Semantic { items, .. }
                | FrameItem::TextReplacement { items, .. } => shapes(items, out),
                FrameItem::Text { .. }
                | FrameItem::TextShaped { .. }
                | FrameItem::Glyph { .. }
                | FrameItem::TextSeparator { .. }
                | FrameItem::Image { .. }
                | FrameItem::Line { .. } => {}
            }
        }
    }
    for (radius, stroke, rounded, red) in [
        ("(bottom: 100%)", "none", true, false),
        ("0pt", "(bottom: 2em + red, x: .25pt + red)", false, true),
        ("(bottom: 100%)", "(bottom: 2em + red, x: .25pt + red)", true, true),
        ("10pt", "2pt + red", true, true),
    ] {
        let source = format!(
            "#rect(width:60pt,height:60pt,fill:blue,radius:{radius},stroke:{stroke})"
        );
        let world = mock_world(&source);
        let mut timings = Timings::default();
        let (result, _) = compile_to_paged_document_full_error(
            &world,
            &world.source,
            false,
            &mut timings,
        );
        let doc = result.expect("valid rectangle source");
        let mut all = Vec::new();
        for page in &doc.pages {
            shapes(&page.items, &mut all);
        }
        let has_round = all.iter().any(|item| matches!(item, FrameItem::Shape { kind: ShapeKind::RoundedRect { .. }, fill: Some(FramePaint::Solid(c)), .. } if color_is(c,[0,116,217])));
        let has_red = all.iter().any(|item| match item {
            FrameItem::Shape { fill: Some(FramePaint::Solid(c)), .. }
                if color_is(c, [255, 65, 54]) =>
            {
                true
            }
            FrameItem::Shape { stroke: Some(s), .. } => {
                matches!(&s.paint, FramePaint::Solid(c) if color_is(c,[255,65,54]))
            }
            FrameItem::Shape { .. }
            | FrameItem::Group { .. }
            | FrameItem::Link { .. }
            | FrameItem::Semantic { .. }
            | FrameItem::TextReplacement { .. }
            | FrameItem::Text { .. }
            | FrameItem::TextShaped { .. }
            | FrameItem::Glyph { .. }
            | FrameItem::TextSeparator { .. }
            | FrameItem::Image { .. }
            | FrameItem::Line { .. } => false,
        });
        assert_eq!(has_round, rounded, "relative corner lost: {source}");
        assert_eq!(has_red, red, "side stroke lost: {source}");
    }
}

#[test]
fn issue_8935_nonrepeating_table_note_reference_compiles() {
    let source = "#set page(width:200pt,height:150pt,margin:10pt)\n#set text(size:10pt)\n#table(columns:1,rows:20pt,inset:2pt,table.header(repeat:false,[H#footnote[NOTE]<note-foo>]),..range(10).map(i=>[body #i]))\nfoo@note-foo";
    let world = mock_world(source);
    let mut timings = Timings::default();
    let doc =
        compile_to_paged_document_full_error(&world, &world.source, false, &mut timings)
            .0
            .expect("one nonrepeating note must resolve its reference");
    let text = doc.plain_text();
    assert_eq!(text.matches("NOTE").count(), 1, "{text:?}");
    assert!(text.contains("foo"), "reference prefix must remain visible: {text:?}");
    assert!(doc.pages.len() > 1, "source must exercise pagination");
}

#[test]
fn issue_8935_repeated_table_note_has_one_logical_member() {
    for second in [false, true] {
        let tail = if second { "after#footnote[SECOND]<second> @second" } else { "" };
        let count = if second { 2 } else { 1 };
        let source = format!("#set page(width:200pt,height:150pt,margin:10pt)\n#set text(size:10pt)\n#table(columns:1,rows:20pt,inset:2pt,table.header([H#footnote[NOTE]<note-foo>]),..range(10).map(i=>[body #i]))\nfoo@note-foo\n{tail}\n#context {{ assert.eq(query(<note-foo>).len(), 1); assert.eq(query(footnote).len(), {count}); assert.eq(counter(footnote).final(), ({count},)); [] }}");
        let world = mock_world(&source);
        let mut timings = Timings::default();
        let doc = compile_to_paged_document_full_error(
            &world,
            &world.source,
            false,
            &mut timings,
        )
        .0
        .expect("repeated paint must retain one labeled logical note");
        let text = doc.plain_text();
        assert!(text.matches('H').count() > 1, "header must repeat: {text:?}");
        assert!(text.contains("NOTE") && text.contains("foo"), "{text:?}");
        if second {
            assert_eq!(text.matches("SECOND").count(), 1, "{text:?}");
        }
    }
}

#[test]
fn issue_8935_distinct_note_declarations_still_reject_duplicate_labels() {
    let world = mock_world("a#footnote[b]<same> c#footnote[d]<same>\n\n@same");
    let mut timings = Timings::default();
    let errors =
        compile_to_paged_document_full_error(&world, &world.source, false, &mut timings)
            .0
            .expect_err("two actual source notes are still ambiguous");
    assert!(
        errors.iter().any(|e| e.described() == "LabelOccursMultiple(same)"),
        "{errors:?}"
    );
}

#[test]
fn png_bytes_pipeline_preserves_source_alias_show_and_geometry() {
    use std::io::Cursor;
    let rgba = image::RgbaImage::from_raw(
        2,
        2,
        vec![255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 255, 255, 0, 128],
    )
    .unwrap();
    let mut data = Cursor::new(Vec::new());
    image::DynamicImage::ImageRgba8(rgba)
        .write_to(&mut data, image::ImageOutputFormat::Png)
        .unwrap();
    let bytes = data.into_inner();
    let literal = bytes.iter().map(u8::to_string).collect::<Vec<_>>().join(",");
    let source = format!(
        r#"#set page(width:100pt,height:100pt,margin:10pt)
#let b=bytes(({literal},))
#let i=image(b,width:40pt,height:20pt,fit:"stretch",alt:"PNG byte source")
#assert.eq(i.func(),image)
#assert(i.has("source"))
#assert.eq(i.source,b)
#assert.eq(i.fields().source,b)
#let alias=i
#show image: it => {{ assert.eq(it.source,b); it }}
#alias
#alias"#
    );
    let world = mock_world(&source);
    let mut timings = Timings::default();
    let (document, _) =
        compile_to_paged_document_full_error(&world, &world.source, false, &mut timings);
    let document = document.expect("PNG byte source and reflection compile");
    fn collect<'a>(items: &'a [FrameItem], images: &mut Vec<&'a FrameItem>) {
        for item in items {
            match item {
                FrameItem::Image { .. } => images.push(item),
                FrameItem::Group { items, .. }
                | FrameItem::Link { items, .. }
                | FrameItem::Semantic { items, .. }
                | FrameItem::TextReplacement { items, .. } => collect(items, images),
                FrameItem::Text { .. }
                | FrameItem::TextShaped { .. }
                | FrameItem::Glyph { .. }
                | FrameItem::TextSeparator { .. }
                | FrameItem::Line { .. }
                | FrameItem::Shape { .. } => {}
            }
        }
    }
    let mut images = Vec::new();
    for page in &document.pages {
        collect(&page.items, &mut images);
    }
    assert_eq!(images.len(), 2);
    for image in images {
        let FrameItem::Image {
            data,
            width,
            height,
            intrinsic_width,
            intrinsic_height,
            alt,
            ..
        } = image
        else {
            unreachable!()
        };
        assert_eq!(data.as_slice(), bytes.as_slice());
        assert_eq!((width.0, height.0), (40.0, 20.0));
        assert_eq!((*intrinsic_width, *intrinsic_height), (2, 2));
        assert_eq!(alt.as_deref(), Some("PNG byte source"));
    }
}

#[test]
fn png_bytes_pipeline_truncation_is_not_success() {
    let world = mock_world("#image(bytes((137,80,78,71,13,10,26,10)))");
    let mut timings = Timings::default();
    let (document, _) =
        compile_to_paged_document_full_error(&world, &world.source, false, &mut timings);
    let errors = document.expect_err("signature-only PNG must fail deep decoding");
    assert!(
        errors
            .iter()
            .any(|e| e.described().starts_with("FailedToDecodeImage(")),
        "{errors:?}"
    );
}

#[cfg(test)]
mod raster_bytes_pipeline_tests {
    use super::*;
    const JPEG: &[u8] = &[
        255, 216, 255, 224, 0, 16, 74, 70, 73, 70, 0, 1, 1, 0, 0, 1, 0, 1, 0, 0, 255,
        219, 0, 67, 0, 2, 1, 1, 1, 1, 1, 2, 1, 1, 1, 2, 2, 2, 2, 2, 4, 3, 2, 2, 2, 2, 5,
        4, 4, 3, 4, 6, 5, 6, 6, 6, 5, 6, 6, 6, 7, 9, 8, 6, 7, 9, 7, 6, 6, 8, 11, 8, 9,
        10, 10, 10, 10, 10, 6, 8, 11, 12, 11, 10, 12, 9, 10, 10, 10, 255, 219, 0, 67, 1,
        2, 2, 2, 2, 2, 2, 5, 3, 3, 5, 10, 7, 6, 7, 10, 10, 10, 10, 10, 10, 10, 10, 10,
        10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10,
        10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10,
        10, 255, 192, 0, 17, 8, 0, 8, 0, 16, 3, 1, 17, 0, 2, 17, 1, 3, 17, 1, 255, 196,
        0, 31, 0, 0, 1, 5, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 2, 3, 4, 5, 6, 7,
        8, 9, 10, 11, 255, 196, 0, 181, 16, 0, 2, 1, 3, 3, 2, 4, 3, 5, 5, 4, 4, 0, 0, 1,
        125, 1, 2, 3, 0, 4, 17, 5, 18, 33, 49, 65, 6, 19, 81, 97, 7, 34, 113, 20, 50,
        129, 145, 161, 8, 35, 66, 177, 193, 21, 82, 209, 240, 36, 51, 98, 114, 130, 9,
        10, 22, 23, 24, 25, 26, 37, 38, 39, 40, 41, 42, 52, 53, 54, 55, 56, 57, 58, 67,
        68, 69, 70, 71, 72, 73, 74, 83, 84, 85, 86, 87, 88, 89, 90, 99, 100, 101, 102,
        103, 104, 105, 106, 115, 116, 117, 118, 119, 120, 121, 122, 131, 132, 133, 134,
        135, 136, 137, 138, 146, 147, 148, 149, 150, 151, 152, 153, 154, 162, 163, 164,
        165, 166, 167, 168, 169, 170, 178, 179, 180, 181, 182, 183, 184, 185, 186, 194,
        195, 196, 197, 198, 199, 200, 201, 202, 210, 211, 212, 213, 214, 215, 216, 217,
        218, 225, 226, 227, 228, 229, 230, 231, 232, 233, 234, 241, 242, 243, 244, 245,
        246, 247, 248, 249, 250, 255, 196, 0, 31, 1, 0, 3, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0,
        0, 0, 0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 255, 196, 0, 181, 17, 0, 2, 1,
        2, 4, 4, 3, 4, 7, 5, 4, 4, 0, 1, 2, 119, 0, 1, 2, 3, 17, 4, 5, 33, 49, 6, 18, 65,
        81, 7, 97, 113, 19, 34, 50, 129, 8, 20, 66, 145, 161, 177, 193, 9, 35, 51, 82,
        240, 21, 98, 114, 209, 10, 22, 36, 52, 225, 37, 241, 23, 24, 25, 26, 38, 39, 40,
        41, 42, 53, 54, 55, 56, 57, 58, 67, 68, 69, 70, 71, 72, 73, 74, 83, 84, 85, 86,
        87, 88, 89, 90, 99, 100, 101, 102, 103, 104, 105, 106, 115, 116, 117, 118, 119,
        120, 121, 122, 130, 131, 132, 133, 134, 135, 136, 137, 138, 146, 147, 148, 149,
        150, 151, 152, 153, 154, 162, 163, 164, 165, 166, 167, 168, 169, 170, 178, 179,
        180, 181, 182, 183, 184, 185, 186, 194, 195, 196, 197, 198, 199, 200, 201, 202,
        210, 211, 212, 213, 214, 215, 216, 217, 218, 226, 227, 228, 229, 230, 231, 232,
        233, 234, 242, 243, 244, 245, 246, 247, 248, 249, 250, 255, 218, 0, 12, 3, 1, 0,
        2, 17, 3, 17, 0, 63, 0, 252, 209, 255, 0, 134, 170, 255, 0, 169, 15, 255, 0, 42,
        159, 253, 170, 191, 170, 63, 226, 153, 127, 245, 85, 255, 0, 229, 143, 255, 0,
        126, 31, 218, 159, 241, 80, 207, 250, 166, 127, 242, 247, 255, 0, 189, 15, 232,
        123, 254, 29, 215, 255, 0, 85, 135, 255, 0, 45, 255, 0, 254, 232, 175, 249, 175,
        255, 0, 136, 161, 255, 0, 80, 159, 249, 83, 255, 0, 180, 63, 199, 255, 0, 248,
        145, 127, 250, 168, 127, 242, 211, 255, 0, 190, 79, 255, 217,
    ];
    const GIF: &[u8] = &[
        71, 73, 70, 56, 57, 97, 16, 0, 8, 0, 129, 0, 0, 255, 255, 0, 0, 255, 0, 255, 0,
        0, 0, 0, 255, 33, 255, 11, 78, 69, 84, 83, 67, 65, 80, 69, 50, 46, 48, 3, 1, 0,
        0, 0, 33, 249, 4, 0, 10, 0, 0, 0, 44, 0, 0, 0, 0, 16, 0, 8, 0, 0, 8, 48, 0, 5, 8,
        28, 40, 48, 128, 193, 131, 6, 9, 18, 68, 136, 80, 225, 64, 134, 7, 29, 22, 132,
        24, 96, 128, 197, 139, 22, 1, 104, 220, 168, 17, 35, 70, 142, 28, 61, 94, 4, 185,
        81, 100, 70, 146, 0, 2, 2, 0, 33, 249, 4, 1, 10, 0, 1, 0, 44, 0, 0, 0, 0, 16, 0,
        8, 0, 129, 0, 255, 255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 8, 21, 0, 1, 8, 28, 72, 176,
        160, 193, 131, 8, 19, 42, 92, 200, 176, 161, 195, 135, 8, 3, 2, 0, 59,
    ];
    const WEBP_LOSSLESS: &[u8] = &[
        82, 73, 70, 70, 58, 0, 0, 0, 87, 69, 66, 80, 86, 80, 56, 76, 46, 0, 0, 0, 47, 15,
        192, 1, 16, 31, 32, 16, 72, 222, 31, 58, 141, 249, 23, 16, 20, 249, 63, 154, 128,
        160, 232, 186, 229, 34, 79, 14, 2, 97, 182, 209, 36, 39, 57, 201, 251, 29, 67,
        68, 255, 163, 244, 195, 246, 1,
    ];
    const WEBP_LOSSY: &[u8] = &[
        82, 73, 70, 70, 144, 0, 0, 0, 87, 69, 66, 80, 86, 80, 56, 88, 10, 0, 0, 0, 16, 0,
        0, 0, 15, 0, 0, 7, 0, 0, 65, 76, 80, 72, 23, 0, 0, 0, 1, 15, 240, 192, 255, 136,
        136, 160, 32, 109, 3, 102, 254, 77, 255, 121, 136, 232, 255, 4, 224, 115, 1, 0,
        86, 80, 56, 32, 82, 0, 0, 0, 144, 3, 0, 157, 1, 42, 16, 0, 8, 0, 1, 64, 38, 37,
        168, 2, 116, 186, 1, 38, 3, 248, 7, 226, 5, 223, 253, 216, 7, 244, 0, 95, 26, 7,
        168, 230, 192, 0, 254, 246, 137, 223, 128, 37, 251, 122, 31, 188, 37, 143, 254,
        102, 233, 188, 20, 63, 252, 142, 120, 224, 15, 255, 75, 131, 255, 77, 155, 255,
        164, 243, 88, 190, 15, 230, 53, 190, 185, 114, 99, 128, 0, 0,
    ];
    const WEBP_OPAQUE: &[u8] = &[
        82, 73, 70, 70, 94, 0, 0, 0, 87, 69, 66, 80, 86, 80, 56, 32, 82, 0, 0, 0, 144, 3,
        0, 157, 1, 42, 16, 0, 8, 0, 1, 64, 38, 37, 168, 2, 116, 186, 1, 38, 3, 248, 7,
        226, 5, 223, 253, 216, 7, 244, 0, 95, 26, 7, 168, 230, 192, 0, 254, 246, 137,
        223, 128, 37, 251, 122, 31, 188, 37, 143, 254, 102, 233, 188, 20, 63, 252, 142,
        120, 224, 15, 255, 75, 131, 255, 77, 155, 255, 164, 243, 88, 190, 15, 230, 53,
        190, 185, 114, 99, 128, 0, 0,
    ];
    const WEBP_ANIMATED: &[u8] = &[
        82, 73, 70, 70, 162, 0, 0, 0, 87, 69, 66, 80, 86, 80, 56, 88, 10, 0, 0, 0, 18, 0,
        0, 0, 15, 0, 0, 7, 0, 0, 65, 78, 73, 77, 6, 0, 0, 0, 0, 0, 0, 0, 0, 0, 65, 78,
        77, 70, 70, 0, 0, 0, 0, 0, 0, 0, 0, 0, 15, 0, 0, 7, 0, 0, 100, 0, 0, 2, 86, 80,
        56, 76, 45, 0, 0, 0, 47, 15, 192, 1, 16, 31, 176, 255, 2, 130, 130, 255, 163, 19,
        16, 20, 249, 63, 154, 128, 160, 232, 57, 211, 35, 251, 22, 0, 97, 182, 209, 36,
        39, 57, 201, 251, 29, 67, 68, 255, 99, 171, 175, 112, 1, 0, 65, 78, 77, 70, 40,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 15, 0, 0, 7, 0, 0, 100, 0, 0, 0, 86, 80, 56, 76, 16,
        0, 0, 0, 47, 15, 192, 1, 0, 7, 208, 255, 232, 127, 255, 3, 17, 209, 255, 0,
    ];
    fn verify_source(data: &[u8]) {
        let literal = data.iter().map(u8::to_string).collect::<Vec<_>>().join(",");
        let source = format!(
            r#"#set page(width:120pt,height:120pt,margin:10pt)
#let s=bytes(({literal},))
#let i=image(s,width:40pt,height:20pt,alt:"raster bytes")
#assert.eq(i.source,s)
#assert(i.has("source"))
#assert.eq(i.fields().source,s)
#assert.eq(i.func(),image)
#show image: it=>{{assert.eq(it.source,s);it}}
#let alias=i
#alias
#alias"#
        );
        let world = mock_world(&source);
        let mut timings = Timings::default();
        let (doc, _) = compile_to_paged_document_full_error(
            &world,
            &world.source,
            false,
            &mut timings,
        );
        let doc = doc.expect("raster bytes source and reflection must compile");
        fn collect<'a>(items: &'a [FrameItem], out: &mut Vec<&'a FrameItem>) {
            for item in items {
                match item {
                    FrameItem::Image { .. } => out.push(item),
                    FrameItem::Group { items, .. }
                    | FrameItem::Link { items, .. }
                    | FrameItem::Semantic { items, .. }
                    | FrameItem::TextReplacement { items, .. } => collect(items, out),
                    FrameItem::Text { .. }
                    | FrameItem::TextShaped { .. }
                    | FrameItem::Glyph { .. }
                    | FrameItem::TextSeparator { .. }
                    | FrameItem::Line { .. }
                    | FrameItem::Shape { .. } => {}
                }
            }
        }
        let mut images = Vec::new();
        for page in &doc.pages {
            collect(&page.items, &mut images);
        }
        assert_eq!(images.len(), 2);
        for item in images {
            let FrameItem::Image {
                data: actual,
                width,
                height,
                intrinsic_width,
                intrinsic_height,
                alt,
                ..
            } = item
            else {
                unreachable!()
            };
            assert_eq!(actual.as_slice(), data);
            assert_eq!((width.0, height.0), (40.0, 20.0));
            assert_eq!((*intrinsic_width, *intrinsic_height), (16, 8));
            assert_eq!(alt.as_deref(), Some("raster bytes"));
        }
    }
    #[test]
    fn raster_bytes_jpeg_source_alias_and_geometry() {
        verify_source(JPEG);
    }
    #[test]
    fn raster_bytes_gif_first_frame_source_alias_and_geometry() {
        verify_source(GIF);
    }
    #[test]
    fn raster_bytes_webp_lossless_source_alias_and_geometry() {
        verify_source(WEBP_LOSSLESS);
    }
    #[test]
    fn raster_bytes_webp_lossy_source_alias_and_geometry() {
        verify_source(WEBP_LOSSY);
    }
    #[test]
    fn raster_bytes_webp_opaque_source_alias_and_geometry() {
        verify_source(WEBP_OPAQUE);
    }
    #[test]
    fn raster_bytes_webp_animated_first_frame_source_alias_and_geometry() {
        verify_source(WEBP_ANIMATED);
    }
    #[test]
    fn raster_bytes_truncated_payloads_are_decode_errors() {
        for data in [vec![255, 216, 255], b"GIF89a".to_vec(), b"RIFF0000WEBP".to_vec()] {
            let literal = data.iter().map(u8::to_string).collect::<Vec<_>>().join(",");
            let world = mock_world(&format!("#image(bytes(({literal},)))"));
            let mut timings = Timings::default();
            let (doc, _) = compile_to_paged_document_full_error(
                &world,
                &world.source,
                false,
                &mut timings,
            );
            let errors = doc.expect_err("truncated raster cannot succeed");
            assert!(
                errors
                    .iter()
                    .any(|e| e.described().starts_with("FailedToDecodeImage(")),
                "{errors:?}"
            );
        }
    }
}

#[test]
fn issue_8935_residual_header_entry_stays_on_each_call_page() {
    let source = r##"#set page(width:200pt,height:150pt,margin:10pt)
#set text(size:10pt)
#table(columns:1,rows:20pt,inset:2pt,
 table.header([H#footnote(numbering:"a")[NOTE]<n>]),
 ..range(10).map(i=>[ROW#i]))
REF:@n
#context { assert.eq(query(<n>).len(),1); assert.eq(query(footnote).len(),1); assert.eq(counter(footnote).final(),(1,)); [] }
"##;
    let world = mock_world(source);
    let doc = compile_to_paged_document_full_error(
        &world,
        &world.source,
        false,
        &mut Timings::default(),
    )
    .0
    .expect("repeated header reference must compile");
    let text: Vec<_> =
        doc.pages.iter().map(|page| frame_items_text(&page.items)).collect();
    assert_eq!(text.len(), 3, "{text:?}");
    assert_eq!(
        text.iter().map(|s| s.matches("NOTE").count()).collect::<Vec<_>>(),
        [1, 1, 1],
        "each physical header needs its entry: {text:?}"
    );
    assert!(text.concat().contains("REF:a"), "original note pattern: {text:?}");
}

#[test]
fn issue_8935_residual_box_entry_stays_with_its_call() {
    let source = format!("#set page(width:200pt,height:150pt,margin:10pt)\n#set text(size:10pt)\n#box(width:30pt)[H#footnote[NOTE]]\n{}", (0..10).map(|i| format!("body {i}")).collect::<Vec<_>>().join("\n\n"));
    let world = mock_world(&source);
    let doc = compile_to_paged_document_full_error(
        &world,
        &world.source,
        false,
        &mut Timings::default(),
    )
    .0
    .expect("ordinary narrow Box note must compile");
    let text: Vec<_> =
        doc.pages.iter().map(|page| frame_items_text(&page.items)).collect();
    assert_eq!(text.len(), 2, "{text:?}");
    assert_eq!(
        text.iter().map(|s| s.matches("NOTE").count()).collect::<Vec<_>>(),
        [1, 0],
        "note must remain on its call page: {text:?}"
    );
}

#[test]
fn issue_8935_residual_ordinary_reference_uses_original_pattern() {
    for (pattern, marker) in [("a", "a"), ("I", "I"), ("1", "1")] {
        let source = format!("H#footnote(numbering:\"{pattern}\")[NOTE]<n>\n\nREF:@n");
        let world = mock_world(&source);
        let doc = compile_to_paged_document_full_error(
            &world,
            &world.source,
            false,
            &mut Timings::default(),
        )
        .0
        .expect("ordinary note reference must compile");
        let text = doc
            .pages
            .iter()
            .map(|page| frame_items_text(&page.items))
            .collect::<String>();
        assert_eq!(text.matches("NOTE").count(), 1, "{text:?}");
        assert!(text.contains(&format!("REF:{marker}")), "{pattern}: {text:?}");
    }
}

#[test]
fn svg_input_fractional_source_alias_and_paint() {
    let source = r##"#set page(width:100pt,height:100pt,margin:10pt)
#let b=bytes("<svg xmlns='http://www.w3.org/2000/svg' width='10.5' height='5.25'><rect width='10.5' height='5.25' fill='red'/></svg>")
#let i=image(b)
#assert.eq(i.source,b)
#assert.eq(i.fields().source,b)
#show image: it => { assert.eq(it.source,b); it }
#i"##;
    let world = mock_world(source);
    let mut timings = Timings::default();
    let (result, _) =
        compile_to_paged_document_full_error(&world, &world.source, false, &mut timings);
    let doc = result.expect("SVG byte image compiles");
    let image = doc.pages[0]
        .items
        .iter()
        .find(|i| matches!(i, FrameItem::Image { .. }))
        .expect("painted image");
    let FrameItem::Image { width, height, data, .. } = image else { unreachable!() };
    assert!((width.0 - 7.875).abs() < 0.001);
    assert!((height.0 - 3.9375).abs() < 0.001);
    assert!(String::from_utf8_lossy(data).contains("path"));
}

#[test]
fn footnote_columns_global_numbering_and_original_references() {
    let source = r##"#let f=footnote
#set f(numbering:"a")
A#f[FIRST]<n>
#{ set footnote(numbering:"I"); [B#footnote[SECOND]<m>] }
C#footnote[THIRD]<p>
N:@n M:@m P:@p
#context { assert.eq(query(footnote).map(n=>n.numbering),("a","I","a")); assert.eq(counter(footnote).final(),(3,)); [] }
"##;
    let w = mock_world(source);
    let doc = compile_to_paged_document_full_error(
        &w,
        &w.source,
        false,
        &mut Timings::default(),
    )
    .0
    .expect("global and local numbering must resolve");
    let text = doc
        .pages
        .iter()
        .map(|p| frame_items_text(&p.items))
        .collect::<String>();
    for expected in ["Aa", "BII", "Cc", "N:a", "M:II", "P:c"] {
        assert!(text.contains(expected), "{expected}: {text}");
    }
}

fn footnote_columns_document(page_columns: bool, boxed: bool) -> PagedDocument {
    let call =
        if boxed { "#box(width:30pt)[A#footnote[NOTE-A]]" } else { "A#footnote[NOTE-A]" };
    let rows = (0..12).map(|i| format!("ROW{i}")).collect::<Vec<_>>().join("\n\n");
    let tail = if boxed { "" } else { "\n#colbreak()\nB#footnote[NOTE-B]" };
    let body = format!("{call}\n\n{rows}{tail}");
    let source = if page_columns {
        format!("#set page(width:200pt,height:150pt,margin:10pt,columns:2)\n#set text(size:10pt)\n{body}")
    } else {
        format!("#set page(width:200pt,height:150pt,margin:10pt)\n#set text(size:10pt)\n#columns(2)[{body}]")
    };
    let w = mock_world(&source);
    compile_to_paged_document_full_error(&w, &w.source, false, &mut Timings::default())
        .0
        .expect("column note source must compile")
}

#[test]
fn footnote_columns_explicit_break_follows_overflow() {
    let doc = footnote_columns_document(false, false);
    let text = doc
        .pages
        .iter()
        .map(|p| frame_items_text(&p.items))
        .collect::<Vec<_>>();
    assert_eq!(text.len(), 2, "{text:?}");
    assert!(!text[0].contains("ROW11"), "{text:?}");
    assert!(
        text[0].contains("NOTE-A")
            && text[1].contains("ROW11")
            && text[1].contains("NOTE-B"),
        "{text:?}"
    );
}
#[test]
fn footnote_columns_physical_page_break_follows_overflow() {
    let doc = footnote_columns_document(true, false);
    let text = doc
        .pages
        .iter()
        .map(|p| frame_items_text(&p.items))
        .collect::<Vec<_>>();
    assert_eq!(text.len(), 2, "{text:?}");
    assert!(
        text[0].contains("ROW11")
            && text[0].contains("NOTE-A")
            && text[1].contains("NOTE-B"),
        "{text:?}"
    );
    assert!(
        footnote_columns_text_x(&doc, "ROW5") > 100.0,
        "the note area must move ROW5 into the second column"
    );
}
fn footnote_columns_text_x(doc: &PagedDocument, needle: &str) -> f64 {
    use typst_core::entities::layout_types::FrameVisitor;
    struct Entry<'a>(&'a str, Vec<f64>);
    impl FrameVisitor for Entry<'_> {
        fn visit_text(&mut self, item: &FrameItem) {
            if let FrameItem::Text { pos, text, .. } = item {
                if text.contains(self.0) {
                    self.1.push(pos.x.0);
                }
            }
        }
        fn visit_text_shaped(&mut self, item: &FrameItem) {
            if let FrameItem::TextShaped { pos, text, .. } = item {
                if text.contains(self.0) {
                    self.1.push(pos.x.0);
                }
            }
        }
    }
    let mut entry = Entry(needle, vec![]);
    entry.visit_items(&doc.pages[0].items);
    *entry.1.first().expect("entry belongs to call page")
}
#[test]
fn footnote_columns_box_in_standalone_container() {
    let doc = footnote_columns_document(false, true);
    assert_eq!(doc.pages.len(), 2);
    let text = frame_items_text(&doc.pages[0].items);
    assert!(!text.contains("ROW11") && text.contains("NOTE-A"), "{text}");
    assert!(
        footnote_columns_text_x(&doc, "NOTE-A") < 100.0,
        "entry belongs to first logical column origin"
    );
}
#[test]
fn footnote_columns_box_in_physical_columns() {
    let doc = footnote_columns_document(true, true);
    assert_eq!(doc.pages.len(), 1);
    assert!(
        footnote_columns_text_x(&doc, "NOTE-A") < 100.0,
        "entry belongs to call column"
    );
}

#[test]
fn svg_fallback_context_rejects_invalid_boolean() {
    for source in [
        r#"#set text(fallback: "bad")
OK"#,
        r#"#text(fallback: "bad")[OK]"#,
    ] {
        let world = mock_world(source);
        let mut timings = Timings::default();
        let (result, _) = compile_to_paged_document_full_error(
            &world,
            &world.source,
            false,
            &mut timings,
        );
        assert!(result.is_err(), "fallback must be a boolean");
    }
}

#[test]
fn subtree_pdf_session_reuses_and_invalidates() {
    let session = PdfCompileSession::new();
    let base = "#for i in range(5) [Paragraph #i.\n\n]";
    let mut world = mock_world(base);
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
    let (first, warnings, _) =
        compile_pdf_in_session(&world, &world.source, options(), &session);
    assert!(first.is_ok(), "{first:?}");
    assert!(warnings.is_empty());
    world.source = world.source.reparse(format!("Prefix\n\n{base}\n\nSuffix")).unwrap();
    let (warm, warnings, _) =
        compile_pdf_in_session(&world, &world.source, options(), &session);
    assert!(warm.is_ok(), "{warm:?}");
    assert!(warnings.is_empty());
    assert!(session.evaluation.stats().0 > 0, "PDF facade did not reuse the intact body");
    let hits = session.evaluation.stats().0;
    world.source = world.source.reparse(base.replace("Paragraph", "Changed")).unwrap();
    let (changed, _, _) =
        compile_pdf_in_session(&world, &world.source, options(), &session);
    assert!(changed.is_ok());
    assert_eq!(session.evaluation.stats().0, hits);
}

#[test]
fn subtree_pdf_session_keeps_asset_guard_after_hit() {
    use typst_core::entities::compiler_features::{Feature, Features};
    let session = PdfCompileSession::new();
    let mut features = Features::empty();
    features.enable(Feature::Bundle);
    let base = "#for i in range(3) [Paragraph #i.]";
    let mut world = mock_world(base);
    let options = || PdfSessionOptions {
        full_error: false,
        document_id: None,
        stream_mode: StreamMode::Verbose,
        pdf_tagged_override: Some(false),
        features,
        pretty_override: None,
        pages_override: None,
        standard_override: None,
    };
    assert!(compile_pdf_in_session(&world, &world.source, options(), &session)
        .0
        .is_ok());
    world.source = world
        .source
        .reparse(format!("{base}\n#asset(\"data.txt\", \"data\")"))
        .unwrap();
    let (result, _, _) =
        compile_pdf_in_session(&world, &world.source, options(), &session);
    let errors = result.unwrap_err();
    assert!(
        errors.iter().any(|e| e.described() == "AssetsOnlyInBundleTarget"),
        "{errors:?}"
    );
    assert!(session.evaluation.stats().0 > 0);
}

#[test]
fn paragraph_pipeline_retains_real_font_products_after_prefix_edit() {
    let mut book = FontBook::new();
    book.push(font_info("Nimbus Sans"));
    let font = Font::from_data(
        std::fs::read(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/fixtures/fonts/NimbusSans-Regular.otf"
        ))
        .unwrap(),
    );
    let world = FontMockWorld {
        library: Library::new(),
        book,
        fonts: vec![Some(font)],
    };
    let base="#set text(font: \"Nimbus Sans\")\n#for i in range(100) [Paragraph #i words.\n\n]";
    let source = Source::new(world.main(), base.into()).unwrap();
    let session = PdfCompileSession::new();
    let compile = |source: &Source, session: &PdfCompileSession| {
        let mut timings = Timings::default();
        let (result, warnings) = super::paged::compile_paged_in_session(
            &world,
            source,
            false,
            Default::default(),
            &mut timings,
            Some(session),
        );
        assert!(warnings.is_empty(), "{warnings:?}");
        result.unwrap().document
    };
    let _ = compile(&source, &session);
    let edited = source.reparse(base.replace("#for", "Prefix\n\n#for")).unwrap();
    let hits = session.paragraphs.stats().0;
    let warm = compile(&edited, &session);
    assert!(
        session.paragraphs.stats().0 > hits,
        "pipeline did not retain paragraph products"
    );
    let cold = compile(&edited, &PdfCompileSession::new());
    assert_eq!(warm.plain_text(), cold.plain_text());
    assert_eq!(format!("{:?}", warm.pages), format!("{:?}", cold.pages));
}

fn paragraph_test_document(
    world: &dyn World,
    source: &Source,
    session: &PdfCompileSession,
) -> PagedDocument {
    let mut timings = Timings::default();
    let (result, warnings) = super::paged::compile_paged_in_session(
        world,
        source,
        false,
        Default::default(),
        &mut timings,
        Some(session),
    );
    assert!(warnings.is_empty(), "{warnings:?}");
    result.unwrap().document
}
fn paragraph_test_font(name: &str) -> Font {
    Font::from_data(
        std::fs::read(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("fixtures/fonts")
                .join(name),
        )
        .unwrap(),
    )
}
fn paragraph_assert_fresh(
    world: &dyn World,
    source: &Source,
    session: &PdfCompileSession,
) {
    let warm = paragraph_test_document(world, source, session);
    let fresh = paragraph_test_document(world, source, &PdfCompileSession::new());
    assert_eq!(warm.plain_text(), fresh.plain_text());
    assert_eq!(format!("{:?}", warm.pages), format!("{:?}", fresh.pages));
}
#[test]
fn paragraph_pipeline_font_replacement_and_prior_availability_invalidate() {
    let mut book = FontBook::new();
    book.push(font_info("First"));
    book.push(font_info("Second"));
    let mut world = FontMockWorld {
        library: Library::new(),
        book,
        fonts: vec![None, Some(paragraph_test_font("NimbusSans-Regular.otf"))],
    };
    let source=Source::new(world.main(),"#set text(font: (\"First\", \"Second\"))\n#for i in range(5) [Paragraph #i words.\n\n]".into()).unwrap();
    let session = PdfCompileSession::new();
    let _ = paragraph_test_document(&world, &source, &session);
    paragraph_assert_fresh(&world, &source, &session);
    assert!(session.paragraphs.stats().0 > 0);
    world.fonts[0] = Some(paragraph_test_font("Cantarell-VF.otf"));
    let misses = session.paragraphs.stats().1;
    paragraph_assert_fresh(&world, &source, &session);
    assert!(
        session.paragraphs.stats().1 > misses,
        "newly available earlier font must miss old owner"
    );
    world.fonts[0] = Some(paragraph_test_font("NotoSans-Regular.ttf"));
    let misses = session.paragraphs.stats().1;
    paragraph_assert_fresh(&world, &source, &session);
    assert!(
        session.paragraphs.stats().1 > misses,
        "same slot with replaced bytes must miss"
    );
}
#[test]
fn paragraph_pipeline_style_width_and_axes_match_fresh() {
    let mut book = FontBook::new();
    book.push(font_info("Cantarell"));
    let world = FontMockWorld {
        library: Library::new(),
        book,
        fonts: vec![Some(paragraph_test_font("Cantarell-VF.otf"))],
    };
    let session = PdfCompileSession::new();
    let base="#set page(width:240pt, height:300pt, margin:12pt)\n#set text(font:\"Cantarell\",size:11pt)\n#for i in range(5) [Paragraph #i words more words.\n\n]";
    let source = Source::new(world.main(), base.into()).unwrap();
    let _ = paragraph_test_document(&world, &source, &session);
    for text in [
        base.replace("240pt", "180pt"),
        base.replace("size:11pt", "size:18pt"),
        base.replace("size:11pt", "size:11pt, weight:700"),
        base.replace("size:11pt", "size:11pt, variations:(wght:750)"),
    ] {
        let edited = source.reparse(text).unwrap();
        let misses = session.paragraphs.stats().1;
        paragraph_assert_fresh(&world, &edited, &session);
        assert!(
            session.paragraphs.stats().1 > misses,
            "changed horizontal dependency must miss"
        );
    }
}

#[test]
fn paragraph_context_outline_reuses_body_products_and_matches_fresh() {
    let mut book = FontBook::new();
    book.push(font_info("Nimbus Sans"));
    let mut world = FontMockWorld {
        library: Library::new(),
        book,
        fonts: vec![Some(paragraph_test_font("NimbusSans-Regular.otf"))],
    };
    let base="#set text(font: \"Nimbus Sans\")\n#set page(width:400pt,height:600pt)\n#outline()\nAlpha\n#for i in range(12) [= Heading #i\n#lorem(30)\n#pagebreak()]";
    let source = Source::new(world.main(), base.into()).unwrap();
    let session = PdfCompileSession::new();
    let _ = paragraph_test_document(&world, &source, &session);
    let hits = session.paragraphs.stats().0;
    let edited = source.reparse(base.replace("Alpha", "Beta")).unwrap();
    paragraph_assert_fresh(&world, &edited, &session);
    assert!(
        session.paragraphs.stats().0 > hits,
        "context path did not retain direct paragraph bodies"
    );
    for text in [base.replace("400pt", "300pt"), base.replace("Heading", "Changed title")]
    {
        let edited = source.reparse(text).unwrap();
        paragraph_assert_fresh(&world, &edited, &session);
    }
    world.fonts[0] = Some(paragraph_test_font("DejaVuSans.ttf"));
    let misses = session.paragraphs.stats().1;
    paragraph_assert_fresh(&world, &source, &session);
    assert!(
        session.paragraphs.stats().1 > misses,
        "replaced font must miss contextual products"
    );
}

#[test]
fn lab_block_independence_reuses_complete_candidate() {
    for body in [
        "#block[#for i in range(40) [Line #i text words. #parbreak()]] OUTSIDE",
        "#block(inset: 2pt, fill: yellow, stroke: 1pt)[#block[#for i in range(40) [Line #i text words. #parbreak()]]] OUTSIDE",
        "#block(breakable: false, width: 80pt, height: 30pt, clip: true)[Line zero] OUTSIDE",
    ] {
        let world=mock_world(&format!("#set page(width:200pt,height:120pt,margin:10pt)\n{body}"));
        INITIAL_LAYOUT_CALLS.with(|n|n.set(0));
        let (result,_)=compile_to_paged_document_full_error(&world,&world.source,false,&mut Timings::default());
        let doc=result.expect("independent block compiles");
        assert!(doc.plain_text().contains("Line") && doc.plain_text().contains("OUTSIDE"));
        for (i,p) in doc.pages.iter().enumerate(){assert_eq!(p.logical_number,i+1);}
        INITIAL_LAYOUT_CALLS.with(|n|assert_eq!(n.get(),1,"complete page-independent Block candidate must be reused: {body}"));
    }
}

#[test]
fn lab_block_independence_keeps_numbering_context_and_unknown_fallback() {
    for source in [
        "#set page(numbering:\"1 / 1\")\n#block[A]",
        "#block[A #context [#counter(page).final().first()]]",
        "#block[$x$]",
    ] {
        let world = mock_world(source);
        INITIAL_LAYOUT_CALLS.with(|n| n.set(0));
        let (result, _) = compile_to_paged_document_full_error(
            &world,
            &world.source,
            false,
            &mut Timings::default(),
        );
        assert!(result.is_ok(), "{result:?}");
        let (module, _) = eval_to_module_with_sink(&world, &world.source);
        assert!(
            !paged::initial_layout_independent(module.unwrap().content().unwrap()),
            "unproved/numbered block must remain outside the reuse proof: {source}"
        );
        if source.contains("numbering:") {
            let doc = result.unwrap();
            assert_eq!(frame_items_text(&doc.pages[0].foreground), "1 / 1");
        }
    }
}

#[test]
fn lab_pad_complete_candidate_is_reused() {
    for body in [
        "#pad(left:2pt,right:3pt,top:1pt,bottom:4pt)[#for i in range(40) [Line #i words. #parbreak()]] OUTSIDE",
        "#pad(left:1em,right:2em)[#block[#pad(top:2pt)[Line words]]] OUTSIDE",
    ] {
        let world=mock_world(&format!("#set page(width:200pt,height:120pt,margin:10pt)\n{body}"));
        INITIAL_LAYOUT_CALLS.with(|n|n.set(0));
        let (result,_)=compile_to_paged_document_full_error(&world,&world.source,false,&mut Timings::default());
        let doc=result.expect("independent Pad compiles");
        assert!(doc.plain_text().contains("Line") && doc.plain_text().contains("OUTSIDE"));
        for (i,p) in doc.pages.iter().enumerate(){assert_eq!(p.logical_number,i+1);}
        INITIAL_LAYOUT_CALLS.with(|n|assert_eq!(n.get(),1,"complete independent Pad candidate must be reused: {body}"));
    }
}
#[test]
fn lab_pad_keeps_unknown_and_contextual_dependencies_outside_proof() {
    for source in [
        "#pad[Total #context counter(page).final().first()]",
        "#pad[$x$]",
        "#set page(numbering: \"1 / 1\")\n#pad[A]",
        "#let s=state(\"x\",0)\n#pad[#s.update(1) #context s.get()]",
    ] {
        let world = mock_world(source);
        let (module, _) = eval_to_module_with_sink(&world, &world.source);
        assert!(
            !paged::initial_layout_independent(module.unwrap().content().unwrap()),
            "{source}"
        );
        let (result, _) = compile_to_paged_document_full_error(
            &world,
            &world.source,
            false,
            &mut Timings::default(),
        );
        assert!(result.is_ok(), "{result:?}");
    }
}

#[test]
fn lab_align_complete_candidate_is_reused() {
    for (page, body) in [
        (
            "width:200pt,height:120pt,margin:10pt",
            "#align(center)[#for i in range(40) [Line #i words. #parbreak()]] OUTSIDE",
        ),
        (
            "width:200pt,height:120pt,margin:10pt",
            "#align(right)[#pad(left:1em)[#block[#align(left)[Line words]]]] OUTSIDE",
        ),
        (
            "width:200pt,height:120pt,margin:10pt",
            "#align(bottom+right)[Line words] OUTSIDE",
        ),
        (
            "width:auto,height:auto,margin:10pt",
            "#align(horizon+center)[Line words] OUTSIDE",
        ),
    ] {
        let world = mock_world(&format!("#set page({page})\n{body}"));
        INITIAL_LAYOUT_CALLS.with(|n| n.set(0));
        let (result, _) = compile_to_paged_document_full_error(
            &world,
            &world.source,
            false,
            &mut Timings::default(),
        );
        let doc = result.expect("independent Align compiles");
        assert!(
            doc.plain_text().contains("Line") && doc.plain_text().contains("OUTSIDE")
        );
        for (i, p) in doc.pages.iter().enumerate() {
            assert_eq!(p.logical_number, i + 1);
        }
        INITIAL_LAYOUT_CALLS.with(|n| {
            assert_eq!(
                n.get(),
                1,
                "complete independent Align candidate must be reused: {body}"
            )
        });
    }
}
#[test]
fn lab_align_keeps_unknown_and_contextual_dependencies_outside_proof() {
    for source in [
        "#align(center)[Total #context counter(page).final().first()]",
        "#align(center)[$x$]",
        "#set page(numbering: \"1 / 1\")\n#align(center)[A]",
        "#let s=state(\"x\",0)\n#align(center)[#s.update(1) #context s.get()]",
        "#align(center)[#place(top)[A]]",
        "#metadata(1) <m>\n#align(center)[#context query(<m>).first().value]",
    ] {
        let world = mock_world(source);
        let (module, _) = eval_to_module_with_sink(&world, &world.source);
        assert!(
            !paged::initial_layout_independent(module.unwrap().content().unwrap()),
            "{source}"
        );
        let (result, _) = compile_to_paged_document_full_error(
            &world,
            &world.source,
            false,
            &mut Timings::default(),
        );
        assert!(result.is_ok(), "{result:?}");
    }
}

#[test]
fn lab_legacy_certificate_reuses_only_after_real_page_snapshot() {
    for body in [
        "#context counter(page).final().first()",
        "#align(center)[#context counter(page).final().first()]",
        "#pad(left:2pt)[#context counter(page).final().first()]",
    ] {
        let world = mock_world(body);
        INITIAL_LAYOUT_CALLS.with(|n| n.set(0));
        let (result, _) = compile_to_paged_document_full_error(
            &world,
            &world.source,
            false,
            &mut Timings::default(),
        );
        let doc = result.expect("context compiles");
        assert_eq!(
            doc.plain_text().trim(),
            "1",
            "final page counter must use real snapshot"
        );
        INITIAL_LAYOUT_CALLS.with(|n|assert_eq!(n.get(),2,"valid physical candidate after real snapshot must avoid third layout: {body}"));
    }
}
#[test]
fn lab_legacy_certificate_rejects_external_date_dependency() {
    let world = crate::world::SystemWorld::for_stdin(
        ".",
        "#context [#repr(datetime.today(offset:0))]".into(),
    );
    let source = world.source(world.main()).unwrap();
    INITIAL_LAYOUT_CALLS.with(|n| n.set(0));
    let (result, _) = compile_to_paged_document_full_error(
        &world,
        &source,
        false,
        &mut Timings::default(),
    );
    assert!(result.is_ok(), "{result:?}");
    INITIAL_LAYOUT_CALLS.with(|n| {
        assert_eq!(n.get(), 3, "untracked date dependency must retain conservative cycle")
    });
}

#[test]
fn lab_legacy_certificate_preserves_changing_world_reads() {
    struct ChangingReadWorld {
        base: crate::world::SystemWorld,
        reads: std::sync::atomic::AtomicUsize,
    }
    impl World for ChangingReadWorld {
        fn library(&self) -> &typst_core::entities::world_types::Library {
            self.base.library()
        }
        fn book(&self) -> &typst_core::entities::font_book::FontBook {
            self.base.book()
        }
        fn main(&self) -> FileId {
            self.base.main()
        }
        fn source(&self, id: FileId) -> FileResult<Source> {
            self.base.source(id)
        }
        fn file(&self, id: FileId) -> FileResult<Bytes> {
            self.base.file(id)
        }
        fn font(&self, index: usize) -> Option<Font> {
            self.base.font(index)
        }
        fn today(
            &self,
            offset: Option<typst_core::entities::duration::Duration>,
        ) -> Option<Datetime> {
            self.base.today(offset)
        }
        fn resolve_path(
            &self,
            id: FileId,
            path: &str,
        ) -> Result<
            typst_core::entities::path::RootedPath,
            typst_core::entities::source_result::Message,
        > {
            self.base.resolve_path(id, path)
        }
        fn read_path(
            &self,
            _path: &typst_core::entities::path::RootedPath,
        ) -> Result<Arc<Vec<u8>>, typst_core::entities::source_result::Message> {
            let value = self.reads.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1;
            Ok(Arc::new(value.to_string().into_bytes()))
        }
    }
    let world = ChangingReadWorld {
        base: crate::world::SystemWorld::for_stdin(
            ".",
            "#context read(\"volatile.txt\")".into(),
        ),
        reads: std::sync::atomic::AtomicUsize::new(0),
    };
    let source = world.source(world.main()).unwrap();
    INITIAL_LAYOUT_CALLS.with(|n| n.set(0));
    let (result, _) = compile_to_paged_document_full_error(
        &world,
        &source,
        false,
        &mut Timings::default(),
    );
    let doc = result.expect("forwarded read succeeds");
    assert_eq!(
        doc.plain_text().trim(),
        "3",
        "external reads must not reuse the second result"
    );
    assert_eq!(world.reads.load(std::sync::atomic::Ordering::SeqCst), 3);
    INITIAL_LAYOUT_CALLS.with(|n| assert_eq!(n.get(), 3));
}

#[test]
fn lab_legacy_certificate_rejects_markup_source_reads() {
    for body in [
        "#context [Total: #counter(page).final().first()]",
        "#align(center)[#context [Total: #counter(page).final().first()]]",
        "#pad(left:2pt)[#context [Total: #counter(page).final().first()]]",
    ] {
        let world = mock_world(body);
        INITIAL_LAYOUT_CALLS.with(|n| n.set(0));
        let (result, _) = compile_to_paged_document_full_error(
            &world,
            &world.source,
            false,
            &mut Timings::default(),
        );
        let doc = result.expect("markup context compiles");
        assert_eq!(doc.plain_text().split_whitespace().collect::<String>(), "Total:1");
        INITIAL_LAYOUT_CALLS.with(|n| {
            eprintln!("MARKUP CONTROL layouts={} body={body}", n.get());
            assert_eq!(
                n.get(),
                3,
                "markup source dependency must retain conservative cycle"
            );
        });
    }
}

#[test]
fn lab_immutable_source_reuses_markup_after_real_snapshot() {
    for body in [
        "#context [Total: #counter(page).final().first()]",
        "#align(center)[#context [Total: #counter(page).final().first()]]",
        "#pad(left:2pt)[#context [Total: #counter(page).final().first()]]",
    ] {
        let world = crate::world::SystemWorld::for_stdin(".", body.into());
        let source = world.source(world.main()).unwrap();
        INITIAL_LAYOUT_CALLS.with(|n| n.set(0));
        let (doc, _) = compile_to_paged_document_full_error(
            &world,
            &source,
            false,
            &mut Timings::default(),
        );
        assert_eq!(
            doc.unwrap().plain_text().split_whitespace().collect::<String>(),
            "Total:1"
        );
        INITIAL_LAYOUT_CALLS.with(|n| {
            assert_eq!(
                n.get(),
                2,
                "immutable input authority must avoid third markup layout: {body}"
            )
        });
    }
}

#[test]
fn lab_immutable_source_rejects_equal_text_different_revision() {
    let body = "#context [Total: #counter(page).final().first()]";
    let world = crate::world::SystemWorld::for_stdin(".", body.into());
    let authority = world.source(world.main()).unwrap();
    let source = Source::new(authority.id(), body.into()).unwrap();
    assert_eq!(source, authority);
    assert!(!std::ptr::eq(source.root(), authority.root()));
    INITIAL_LAYOUT_CALLS.with(|n| n.set(0));
    let (doc, _) = compile_to_paged_document_full_error(
        &world,
        &source,
        false,
        &mut Timings::default(),
    );
    assert_eq!(
        doc.unwrap().plain_text().split_whitespace().collect::<String>(),
        "Total:1"
    );
    INITIAL_LAYOUT_CALLS.with(|n| {
        assert_eq!(n.get(), 3, "same id/hash/bytes cannot certify another revision")
    });
}

fn text_with_bibliography(body: &str, style: &str) -> String {
    let program = format!(
        "{body}\n#bibliography(bytes(\"@article{{knuth, title={{Art}}, author={{Knuth, Donald}}, year={{1968}}, journal={{J}}, volume={{3}}, doi={{10.1/abc}}}}\"), title: none{style})"
    );
    let world = crate::world::SystemWorld::for_stdin(".", program);
    let source = world.source(world.main()).unwrap();
    let (doc, _) = compile_to_paged_document_full_error(
        &world,
        &source,
        false,
        &mut Timings::default(),
    );
    doc.unwrap_or_else(|errors| panic!("{body}: {errors:?}"))
        .plain_text()
        .split_whitespace()
        .collect()
}

#[test]
fn references_compile_in_a_document_with_a_bibliography() {
    for (body, expected) in [
        ("@knuth", "[1]"),
        ("@knuth[p. 3]", "[1,p.3]"),
        ("#ref(<knuth>)", "[1]"),
        ("#set heading(numbering: \"1.\")\n= A <a>\n@a", "1.ASection1"),
    ] {
        let text = text_with_bibliography(body, "");
        assert!(text.starts_with(expected), "{body}: {text}");
    }
}

#[test]
fn references_compile_with_every_bibliography_entry_layout() {
    for (style, expected) in [("apa", "(Knuth,1968)"), ("mla", "(Knuth)")] {
        let text = text_with_bibliography("@knuth", &format!(", style: \"{style}\""));
        assert!(text.starts_with(expected), "{style}: {text}");
    }
}

#[test]
fn show_rules_on_a_bibliography_keep_its_references_and_one_title() {
    for (rule, page, expected) in [
        ("set text(8pt)", "", "1[1]Bibliography[1]Knuth"),
        ("it => it", "", "1[1]Bibliography[1]Knuth"),
        ("none", "", "0[1]"),
        ("it => it", "#set page(numbering: \"1\")\n", "1[1]Bibliography[1]Knuth"),
        ("none", "#set page(numbering: \"1\")\n", "0[1]"),
    ] {
        let program = format!(
            "{page}#show bibliography: {rule}\n#context query(heading).len() @knuth\n#bibliography(bytes(\"@article{{knuth, title={{Art}}, author={{Knuth, Donald}}, year={{1968}}, journal={{J}}}}\"), style: \"ieee\")"
        );
        let world = crate::world::SystemWorld::for_stdin(".", program);
        let source = world.source(world.main()).unwrap();
        let (doc, _) = compile_to_paged_document_full_error(
            &world,
            &source,
            false,
            &mut Timings::default(),
        );
        let text: String = doc
            .unwrap_or_else(|errors| panic!("{page}{rule}: {errors:?}"))
            .plain_text()
            .replace("D. Knuth", "Knuth")
            .split_whitespace()
            .collect();
        assert!(text.starts_with(expected), "{page}{rule}: {text}");
    }
}

#[test]
fn citation_supplements_take_the_locator_position_of_the_style() {
    for (body, style, expected) in [
        ("@knuth[p. _3_]", "ieee", "[1,p.3]"),
        ("#cite(<knuth>, form: \"prose\", supplement: [p. 3])", "apa", "Knuth(1968,p.3)"),
        ("@knuth[p. 3]", "chicago-author-date", "(Knuth1968,p.3)"),
        ("@knuth[p. 3]", "mla", "(Knuth,p.3)"),
    ] {
        let text = text_with_bibliography(body, &format!(", style: \"{style}\""));
        assert!(text.starts_with(expected), "{style}: {text}");
    }
}

#[test]
fn heading_after_a_bibliography_keeps_its_location() {
    let program = "@knuth #context query(heading).map(h => h.location().page())\n\
        #bibliography(bytes(\"@article{knuth, title={Art}, author={Knuth, Donald}, year={1968}, journal={J}}\"), title: none)\n\
        #pagebreak()\n= Z";
    let world = crate::world::SystemWorld::for_stdin(".", program.into());
    let source = world.source(world.main()).unwrap();
    let (doc, _) = compile_to_paged_document_full_error(
        &world,
        &source,
        false,
        &mut Timings::default(),
    );
    let text: String = doc.unwrap().plain_text().split_whitespace().collect();
    assert!(text.starts_with("[1](2,)"), "{text}");
}

#[test]
fn citations_from_references_are_numbered_by_first_use() {
    for setup in ["", "#set page(numbering: \"1\", header: [H])\n"] {
        let program = format!(
            "{setup}@bb x @aa #context [#query(cite).len() #query(ref).len()]\n\
            #bibliography(bytes(\"@article{{aa, title={{A}}, author={{Aaa, D}}, year={{1968}}, journal={{J}}}}\n@article{{bb, title={{B}}, author={{Bbb, D}}, year={{1969}}, journal={{J}}}}\"), title: none)"
        );
        let world = crate::world::SystemWorld::for_stdin(".", program);
        let source = world.source(world.main()).unwrap();
        let (doc, _) = compile_to_paged_document_full_error(
            &world,
            &source,
            false,
            &mut Timings::default(),
        );
        let text: String = doc.unwrap().plain_text().split_whitespace().collect();
        assert!(text.contains("[1]x[2]22[1]D.Bbb"), "{setup}: {text}");
    }
}

const THREE_ENTRIES: &str =
    "@book{zeta, author={Zeta, Ann}, title={Zulu}, year={2001}, publisher={ZP}} \
    @book{alpha, author={Alpha, Bob}, title={Able}, year={2002}, publisher={AP}} \
    @book{mid, author={Mid, Cy}, title={Mike}, year={2003}, publisher={MP}}";

fn text_with_three_entries(program: &str) -> String {
    let program = program.replace("BIB", &format!("bytes(\"{THREE_ENTRIES}\")"));
    let world = crate::world::SystemWorld::for_stdin(".", program.clone());
    let source = world.source(world.main()).unwrap();
    let (doc, _) = compile_to_paged_document_full_error(
        &world,
        &source,
        false,
        &mut Timings::default(),
    );
    doc.unwrap_or_else(|errors| panic!("{program}: {errors:?}"))
        .plain_text()
        .split_whitespace()
        .collect()
}

#[test]
fn bibliography_lists_only_the_cited_entries_unless_full() {
    const MID: &str = "[1]C.Mid,Mike.MP,2003.";
    const MID_THEN_REST: &str =
        "[1]C.Mid,Mike.MP,2003.[2]A.Zeta,Zulu.ZP,2001.[3]B.Alpha,Able.AP,2002.";
    for (program, expected) in [
        ("x\n#bibliography(BIB)", "xBibliography".to_string()),
        ("x\n#bibliography(BIB, full: false)", "xBibliography".to_string()),
        ("x\n#bibliography(BIB, title: none)\ny", "xy".to_string()),
        (
            "x\n#bibliography(BIB, full: true)",
            "xBibliography[1]A.Zeta,Zulu.ZP,2001.[2]B.Alpha,Able.AP,2002.[3]C.Mid,Mike.MP,2003."
                .to_string(),
        ),
        ("x @mid\n#bibliography(BIB)", format!("x[1]Bibliography{MID}")),
        ("x #cite(<mid>)\n#bibliography(BIB)", format!("x[1]Bibliography{MID}")),
        ("x #hide[@mid]\n#bibliography(BIB)", format!("xBibliography{MID}")),
        (
            "x @mid\n#bibliography(BIB, full: true)",
            format!("x[1]Bibliography{MID_THEN_REST}"),
        ),
        (
            "#set bibliography(full: true)\nx @mid\n#bibliography(BIB)",
            format!("x[1]Bibliography{MID_THEN_REST}"),
        ),
        (
            "#set bibliography(full: true)\nx @mid\n#bibliography(BIB, full: false)",
            format!("x[1]Bibliography{MID}"),
        ),
        (
            "#show bibliography: set bibliography(full: true)\nx @mid\n#bibliography(BIB)",
            format!("x[1]Bibliography{MID_THEN_REST}"),
        ),
        (
            "x @mid x @zeta x @mid\n#bibliography(BIB)",
            format!("x[1]x[2]x[1]Bibliography{MID}[2]A.Zeta,Zulu.ZP,2001."),
        ),
        ("x\n#bibliography(BIB, style: \"apa\")", "xBibliography".to_string()),
        (
            "x @zeta\n#bibliography(BIB, style: \"apa\")",
            "x(Zeta,2001)BibliographyZeta,A.(2001).Zulu.ZP.".to_string(),
        ),
        (
            "x @zeta\n#bibliography(BIB, style: \"apa\", full: true)",
            "x(Zeta,2001)BibliographyAlpha,B.(2002).Able.AP.Mid,C.(2003).Mike.MP.Zeta,A.(2001).Zulu.ZP."
                .to_string(),
        ),
        (
            "x @zeta\n#bibliography(BIB, style: \"mla\")",
            "x(Zeta)BibliographyZeta,Ann.Zulu.ZP,2001.".to_string(),
        ),
    ] {
        assert_eq!(text_with_three_entries(program), expected, "{program}");
    }
}

#[test]
fn citations_outside_the_body_text_keep_their_bibliography_entry() {
    for (program, citation) in [
        ("x#footnote[see @mid]\n#bibliography(BIB)", "see[1]"),
        ("#set page(header: [H @mid])\nx\n#bibliography(BIB)", "x"),
        ("x #context [@mid]\n#bibliography(BIB)", "x[1]"),
        ("#figure([F], caption: [C @mid])\n#bibliography(BIB)", "C[1]"),
        ("#bibliography(BIB)\nx @mid", "x[1]"),
    ] {
        let text = text_with_three_entries(program);
        assert!(text.contains(citation), "{program}: {text}");
        assert!(text.contains("[1]C.Mid,Mike.MP,2003."), "{program}: {text}");
        assert!(!text.contains("Zeta") && !text.contains("Alpha"), "{program}: {text}");
    }
}

#[test]
fn bibliography_title_is_numbered_only_by_a_show_set_rule() {
    const ENTRY: &str = "[1]C.Mid,Mike.MP,2003.";
    for page in ["", "#set page(numbering: \"1\")\n"] {
        for (setup, expected) in [
            ("", format!("1.Ax[1]Bibliography{ENTRY}(1,)2.B")),
            (
                "#show bibliography: set heading(numbering: \"I.\")\n",
                format!("1.Ax[1]II.Bibliography{ENTRY}(2,)3.B"),
            ),
            (
                "#show bibliography: set text(8pt)\n",
                format!("1.Ax[1]Bibliography{ENTRY}(1,)2.B"),
            ),
            (
                "#show bibliography: it => it\n",
                format!("1.Ax[1]Bibliography{ENTRY}(1,)2.B"),
            ),
        ] {
            let text = text_with_three_entries(&format!(
                "{page}#set heading(numbering: \"1.\")\n{setup}= A\nx @mid\n#bibliography(BIB)\n#context counter(heading).get()\n= B"
            ));
            assert!(text.starts_with(&expected), "{page}{setup}: {text}");
        }
    }
    let outlined = text_with_three_entries(
        "#set heading(numbering: \"1.\")\n#outline()\n= A\n#bibliography(BIB)\n= B",
    );
    assert!(
        outlined.contains("Bibliography") && !outlined.contains("2.Bibliography"),
        "{outlined}"
    );
    assert!(outlined.ends_with("1.ABibliography2.B"), "{outlined}");
    let shown = text_with_three_entries(
        "#set heading(numbering: \"1.\")\n#show heading: it => [(#it.body)#repr(it.numbering)]\n= A\n#bibliography(BIB)",
    );
    assert_eq!(shown, "(A)\"1.\"(Bibliography)none");
}

fn shown_reference_text(program: String) -> String {
    let world = crate::world::SystemWorld::for_stdin(".", program.clone());
    let source = world.source(world.main()).unwrap();
    let (doc, _) = compile_to_paged_document_full_error(
        &world,
        &source,
        false,
        &mut Timings::default(),
    );
    doc.unwrap_or_else(|errors| panic!("{program}: {errors:?}"))
        .plain_text()
        .split_whitespace()
        .collect()
}

#[test]
fn show_rules_that_return_a_reference_keep_its_text() {
    for (rules, expected) in [
        ("#show ref: it => it", "Section1"),
        ("#show ref: it => [(#it)]", "(Section1)"),
        ("#show ref: it => box(it)", "Section1"),
        ("#show ref: it => [#it #it]", "Section1Section1"),
        ("#show ref: set text(red)", "Section1"),
        (
            "#show ref: it => [(#it)]\n#show ref: it => [<#it>]\n#show ref: set text(red)",
            "<(Section1)>",
        ),
        ("#show ref: it => [X]", "X"),
    ] {
        let text = shown_reference_text(format!(
            "#set heading(numbering: \"1.\")\n{rules}\n= A <a>\n@a"
        ));
        assert_eq!(text, format!("1.A{expected}"), "{rules}");
    }
}

#[test]
fn show_rules_that_return_a_reference_keep_its_supplement_and_form() {
    let text = shown_reference_text(
        "#set page(numbering: \"1\", footer: none)\n#show ref: it => [(#it)]\n\
         #figure([F], caption: [C]) <f>\n@f @f[Sup] #ref(<f>, form: \"page\")"
            .into(),
    );
    assert_eq!(text, "FFigure1:C(Figure1)(Sup1)(page1)");
}

#[test]
fn a_shown_reference_is_one_occurrence() {
    for rule in ["it => [(#it)]", "it => [#it #it]", "set text(red)"] {
        let text = shown_reference_text(format!(
            "#set heading(numbering: \"1.\")\n#show ref: {rule}\n= A <a>\n@a @a \
             #context [n#query(ref).len()]"
        ));
        assert!(text.ends_with("Section1n2") || text.ends_with(")n2"), "{rule}: {text}");
    }
}

#[test]
fn a_shown_reference_reports_a_missing_label_at_the_reference() {
    let program = "#show ref: it => it\n@nada";
    let world = crate::world::SystemWorld::for_stdin(".", program.into());
    let source = world.source(world.main()).unwrap();
    let (doc, _) = compile_to_paged_document_full_error(
        &world,
        &source,
        false,
        &mut Timings::default(),
    );
    let errors = doc.unwrap_err();
    let range = source.span_byte_range(errors[0].span).unwrap();
    assert_eq!(&program[range], "@nada", "{errors:?}");
}

#[test]
fn show_cite_rules_reach_the_citation_of_a_reference() {
    let wrap = "#show cite: it => [(#it)]\n";
    for setup in ["", "#set page(numbering: \"1\")\n"] {
        for (body, expected) in [
            (format!("{wrap}@knuth"), "([1])11"),
            (format!("{wrap}@knuth[p. 3]"), "([1,p.3])11"),
            (format!("#show ref: it => [\\<#it\\>]\n{wrap}@knuth"), "<([1])>11"),
            (format!("#show ref: it => it\n{wrap}@knuth, @knuth"), "([1]),([1])22"),
            ("#show cite: it => [!]\n@knuth".into(), "!11"),
            ("@knuth[p. #context 3]".into(), "[1,p.3]11"),
        ] {
            let body = format!(
                "{setup}{body}#context query(cite).len()#context query(ref).len()"
            );
            let text = text_with_bibliography(&body, "");
            assert!(text.starts_with(expected), "{body}: {text}");
        }
    }
}

#[test]
fn show_cite_rules_keep_contexts_and_references_in_the_supplement() {
    for setup in ["", "#set page(numbering: \"1\")\n"] {
        for (body, expected) in [
            ("#show cite: it => [(#it)]\n@knuth[p. #context 3]", "([1,p.3])1"),
            ("#show cite: it => [(#it)]\n@knuth[p. @knuth]", "([1,p.([1])])2"),
            (
                "#show cite: it => it\n#cite(<knuth>, supplement: [p. @knuth])",
                "[1,p.[1]]2",
            ),
            ("#show cite: set text(red)\n@knuth[p. #context 3]", "[1,p.3]1"),
        ] {
            let body = format!("{setup}{body}#context query(cite).len()");
            let text = text_with_bibliography(&body, "");
            assert!(text.starts_with(expected), "{body}: {text}");
        }
    }
}

mod locatable_selectors_package {
    use super::*;

    fn errors(source: &str) -> Vec<String> {
        let world = mock_world(source);
        let mut timings = Timings::default();
        let (result, _) = compile_to_paged_document_full_error(
            &world,
            &world.source,
            false,
            &mut timings,
        );
        match result {
            Ok(_) => Vec::new(),
            Err(errors) => errors
                .iter()
                .flat_map(|error| {
                    std::iter::once(error.described()).chain(
                        error
                            .described_hints()
                            .into_iter()
                            .map(|hint| format!("hint {hint}")),
                    )
                })
                .collect(),
        }
    }

    fn check(source: &str, expected: &[&str]) {
        assert_eq!(errors(source), expected, "{source}");
    }

    #[test]
    fn locate_needs_exactly_one_target() {
        check("#context locate(<intro>)", &["LabelDoesNotExist(intro)"]);
        check(
            "= I <intro>\n= I <intro>\n#context locate(<intro>)",
            &["LabelOccursMultiple(intro)"],
        );
        check("#context locate(heading)", &["SelectorMatchesNothing"]);
        check("= I\n= J\n#context locate(heading)", &["SelectorMatchesMultiple"]);
        check(
            "= I\n#figure[x]\n#context locate(selector(heading).or(figure))",
            &["SelectorMatchesMultiple"],
        );
        check("#let f() = context locate(<zz>)\n#f()", &["LabelDoesNotExist(zz)"]);
        for accepted in [
            "= I <a>\n#context locate(<a>).page()",
            "= I\n#context locate(heading).page()",
            "#context locate(here()).page()",
            "= I <a>\n#context locate(selector(<a>)).page()",
            "#context locate(<a>).page()\n#pagebreak()\n= A <a>",
            "#show heading: it => { let l = locate(<a>); it }\n= A <a>",
            "#context if query(<a>).len() > 0 { locate(<a>) }",
        ] {
            check(accepted, &[]);
        }
    }

    #[test]
    fn locate_and_query_need_a_context_and_an_element() {
        let context = [
            "ContextRequired",
            "hint TryWrappingInContext",
            "hint ContextShouldWrapDependents",
        ];
        for name in ["locate", "query"] {
            check(&format!("= I <a>\n#{name}(<a>)"), &context);
            for text in [
                "\"heading\"",
                "\"<a>\"",
                "regex(\"a\")",
                "selector(heading).or(regex(\"a\"))",
            ] {
                check(&format!("#context {name}({text})"), &["TextNotLocatable"]);
            }
        }
        check("#context locate()", &["MissingArgument(selector)"]);
        check("#context query()", &["MissingArgument(target)"]);
        check("= I <a>\n#context query(selector(<a>)).len()", &[]);
    }
}

fn referenced_heading_text(setup: &str, body: &str) -> String {
    let program =
        format!("{setup}#set heading(numbering: \"1.\")\n= A <a>\n{body}\n@a\n");
    let world = crate::world::SystemWorld::for_stdin(".", program);
    let source = world.source(world.main()).unwrap();
    let (doc, _) = compile_to_paged_document_full_error(
        &world,
        &source,
        false,
        &mut Timings::default(),
    );
    doc.unwrap_or_else(|errors| panic!("{body}: {errors:?}"))
        .plain_text()
        .split_whitespace()
        .collect()
}

#[test]
fn references_compile_next_to_tables_with_locatable_cells() {
    for (setup, body, expected) in [
        ("", "#table([*x*])", "1.AxSection1"),
        ("", "#table([@a])", "1.ASection1Section1"),
        ("", "#grid([@a])", "1.ASection1Section1"),
        ("", "#grid([*x*])", "1.AxSection1"),
        ("", "#table([= B <b>])", "1.A2.BSection1"),
        ("", "#table([#table([*x*])])", "1.AxSection1"),
        (
            "",
            "#table(columns: 2, table.cell(colspan: 2)[*x*], [y], [_z_])",
            "1.AxyzSection1",
        ),
        (
            "#set page(height: 3cm, margin: 5mm)\n",
            "#table(table.header([*h*]), [*1*], [*2*], [*3*], [*4*])",
            "1.Ah1h23h4Section1",
        ),
    ] {
        assert_eq!(referenced_heading_text(setup, body), expected, "{body}");
    }
}

#[test]
fn heading_after_a_table_with_locatable_cells_keeps_its_location() {
    let text = referenced_heading_text(
        "#context query(heading).map(h => h.location().page())\n",
        "#table([*x*], [_y_])\n#pagebreak()\n= Z",
    );
    assert_eq!(text, "(1,2)1.Axy2.ZSection1");
}

#[test]
fn table_cells_show_their_context_blocks_and_references() {
    for (body, expected) in [
        ("#table([#context 7])", "1.A7Section1"),
        ("#table([x #context [(#counter(heading).get().first())]])", "1.Ax(1)Section1"),
        (
            "#show table.cell: it => it\n#table([@a], [#context 7])",
            "1.ASection17Section1",
        ),
        ("#show table.cell: strong\n#table([@a], [#context 7])", "1.ASection17Section1"),
        (
            "#table(table.header([@a]), [#context 7], table.footer([@a]))",
            "1.ASection17Section1Section1",
        ),
        ("#table(columns: 2, [@a], [#table([@a])])", "1.ASection1Section1Section1"),
    ] {
        assert_eq!(referenced_heading_text("", body), expected, "{body}");
    }
}

#[test]
fn repeated_context_value_in_table_cells_is_evaluated_at_each_cell() {
    let program = "#let c = counter(\"c\")\n#let k = context c.get().first()\n\
        #table(columns: 3, [1] + c.update(1), k, [2] + c.update(2), k, k)";
    let world = crate::world::SystemWorld::for_stdin(".", program.into());
    let source = world.source(world.main()).unwrap();
    let (doc, _) = compile_to_paged_document_full_error(
        &world,
        &source,
        false,
        &mut Timings::default(),
    );
    let text: String = doc.unwrap().plain_text().split_whitespace().collect();
    assert_eq!(text, "11222");
    let html = compile_to_html_string_with_features_and_serialization(
        &world,
        &source,
        typst_core::entities::compiler_features::Features::html(),
        crate::export::HtmlSerializationMode::Crystalline,
    )
    .0
    .unwrap();
    let cells: Vec<_> = html
        .split("<td>")
        .skip(1)
        .map(|cell| cell.split("</td>").next().unwrap())
        .collect();
    assert_eq!(cells, ["1", "1", "2", "2", "2", ""]);
}

#[test]
fn fractional_box_repeat_keeps_its_line_through_hanging_paragraph_and_heading() {
    let page = "#set page(width: 180pt, height: auto, margin: 10pt)\n";
    let line = "Q #box(width: 1fr, repeat[.]) Z";
    let measure = |body: &str| {
        let doc = p1502_compile_paged(&format!("{page}{body}\n"));
        let text = doc.plain_text();
        let items = &doc.pages[0].items;
        let q = p1408_text_x(items, "Q").expect("prefix Q must exist");
        let dot = p1408_text_x(items, ".").expect("repeated dot must exist");
        let z = p1408_text_x(items, "Z").expect("suffix Z must exist");
        (text.matches('.').count(), q, dot, z)
    };
    let plain = measure(line);
    let strong = measure(&format!("#strong[{line}]"));
    for control in [plain, strong] {
        assert!(
            control.0 > 1 && control.1 < control.2 && control.3 > 150.0,
            "{control:?}"
        );
    }
    for (control, body) in [
        (plain, format!("#par(hanging-indent: 1em)[{line}]")),
        (plain, format!("= H <a>\n#link(<a>)[{line}]")),
        (strong, format!("#strong(par(hanging-indent: 1em)[{line}])")),
        (strong, format!("#strong(block(par(hanging-indent: 1em)[{line}]))")),
        (strong, format!("= H <a>\n#strong(link(<a>)[{line}])")),
    ] {
        let actual = measure(&body);
        assert_eq!(actual.0, control.0, "{body}: {actual:?} vs {control:?}");
        for (a, c) in
            [(actual.1, control.1), (actual.2, control.2), (actual.3, control.3)]
        {
            assert!((a - c).abs() < 0.01, "{body}: {actual:?} vs {control:?}");
        }
    }
}

#[test]
fn uncertified_fractional_repeat_box_fills_only_its_line_share() {
    let page = "#set page(width: 180pt, height: auto, margin: 10pt)\n";
    let line = "K #box(width: 1fr, repeat[.]) Z";
    let words = "aa bb cc dd ee ff gg hh ii jj kk ll mm nn oo pp qq rr ss tt uu vv";
    for body in [
        format!("#set par(justify: true)\n{line}"),
        format!("#text(tracking: 1pt)[{line}]"),
        format!("#text(tracking: 1pt, block[{line}])"),
        format!("{words} {line}"),
        format!("#par(hanging-indent: 2em)[{words} {line}]"),
    ] {
        let doc = p1502_compile_paged(&format!("{page}{body}\n"));
        let mut found = Vec::new();
        fractional_text_world_positions(
            &doc.pages[0].items,
            typst_core::entities::layout_types::TransformMatrix::identity(),
            &mut |text, x, y| found.push((text.to_string(), x, y)),
        );
        let at = |needle: &str| {
            found
                .iter()
                .find(|(text, _, _)| text.contains(needle))
                .map(|(_, x, y)| (*x, *y))
                .unwrap_or_else(|| panic!("{body}: {needle} must exist"))
        };
        let (k, z) = (at("K"), at("Z"));
        let dots: Vec<_> = found.iter().filter(|(text, _, _)| text == ".").collect();
        assert!(dots.len() > 1, "{body}: {found:?}");
        assert!(z.0 > 150.0 && (k.1 - z.1).abs() < 0.01, "{body}: K={k:?} Z={z:?}");
        for (_, x, y) in dots {
            assert!(
                *x > k.0 && *x < z.0 && (*y - z.1).abs() < 0.01,
                "{body}: dot {x},{y} K={k:?} Z={z:?}"
            );
        }
    }
}

#[test]
fn first_line_indent_follows_the_paragraph_situation() {
    let page = "#set page(width: 180pt, height: auto, margin: 10pt)\n";
    let x = |body: &str, needle: &str| {
        let doc = p1502_compile_paged(&format!("{page}{body}\n"));
        doc.pages
            .iter()
            .find_map(|page| p1408_text_x(&page.items, needle))
            .unwrap_or_else(|| panic!("{body}: {needle} must exist"))
    };
    let set = "#set par(first-line-indent: 10pt)\n";
    let all = "#set par(first-line-indent: (amount: 10pt, all: true))\n";
    for (body, needle, expected) in [
        (format!("{set}P\n\nA"), "P", 10.0),
        (format!("{set}P\n\nA"), "A", 20.0),
        (format!("P\n\n{set}A\n\nB"), "A", 20.0),
        (format!("P\n\n{set}A\n\nB"), "B", 20.0),
        (format!("{all}P\n\nA"), "P", 20.0),
        ("#par(first-line-indent: (amount: 10pt, all: true))[A B]".into(), "A", 20.0),
        ("P\n\n#par(first-line-indent: 10pt)[A B]".into(), "A", 20.0),
        (format!("{set}P\n\n= H\nA"), "A", 10.0),
        (format!("{set}P\n\n#block[X]\nA"), "A", 10.0),
        (format!("{all}= H\nA"), "A", 20.0),
        (format!("{set}P\n#v(1em)\nA"), "A", 20.0),
        (format!("{set}#block[P\n\nA]"), "A", 20.0),
        (format!("{set}P\n\n#colbreak()\nA"), "A", 10.0),
    ] {
        let actual = x(&body, needle);
        assert!(
            (actual - expected).abs() < 0.01,
            "{body}: {needle} at {actual}, expected {expected}"
        );
    }
    let listed = format!("{all}- A\n\n  B");
    assert!((x(&listed, "B") - x(&listed, "A") - 10.0).abs() < 0.01, "{listed}");
    let centered = |prefix: &str| x(&format!("{prefix}P\n\n#align(center)[A]"), "A");
    assert!((centered(set) - centered("")).abs() < 0.01, "center keeps no indent");
}

#[test]
fn show_rules_that_return_their_element_in_a_context_keep_its_text() {
    for (program, expected) in [
        ("#show heading: it => context [#it]\n= A", "A"),
        ("#show heading: it => context context [#it]\n= A", "A"),
        ("#show link: it => context [#it]\n#link(\"a\")[b]", "b"),
        (
            "#set heading(numbering: \"1.\")\n\
             #show ref: it => context [#it #here().page()]\n= Sec <a>\n@a",
            "1.SecSection11",
        ),
        (
            "#show heading: it => context [#it]\n\
             #show heading: it => context [(#it)]\n= A\n== B",
            "(A)(B)",
        ),
        ("#show list: it => context [x#it]\n- a\n- b", "x•a•b"),
        ("#show terms: it => context [x#it]\n/ a: b", "xab"),
        ("#show table: it => context [x#it]\n#table([a], [b])", "xab"),
        ("#show table: it => context it\n#table([a])", "a"),
        (
            "#show table: it => context [x#it]\n#show table.cell: it => [y#it]\n#table([a])",
            "xya",
        ),
    ] {
        assert_eq!(shown_reference_text(program.into()), expected, "{program}");
    }
}

fn show_depth_error(program: &str) -> String {
    let world = crate::world::SystemWorld::for_stdin(".", program.into());
    let source = world.source(world.main()).unwrap();
    let (doc, _) = compile_to_paged_document_full_error(
        &world,
        &source,
        false,
        &mut Timings::default(),
    );
    let errors = doc.err().unwrap_or_else(|| panic!("{program} compiled"));
    assert_eq!(
        errors[0].message.key,
        typst_core::entities::source_result::MessageKey::MaxShowRuleDepth,
        "{program}"
    );
    let range = source.span_byte_range(errors[0].span).unwrap();
    program[range].to_string()
}

#[test]
fn endless_show_rules_in_a_context_report_the_show_depth() {
    for (program, at) in [
        ("#show list: it => context list([b])\n- a", "list([b])"),
        ("#show table: it => context table([b])\n#table([a])", "table([b])"),
        ("#let f(n) = context f(n + 1)\n#f(0)", "f(n + 1)"),
    ] {
        assert_eq!(show_depth_error(program), at, "{program}");
    }
    // Vanilla points at `= B` and `link("x")[q]`; markup inside a context body
    // has no origin of its own yet, so only the enclosing body is required.
    for (program, at) in [
        ("#show heading: it => context [= B]\n= A", "= B"),
        (
            "#show link: it => context [#link(\"x\")[q]]\n#link(\"a\")[b]",
            "link(\"x\")[q]",
        ),
    ] {
        let found = show_depth_error(program);
        assert!(found.contains(at), "{program}: {found}");
    }
}

#[test]
fn nested_contexts_share_the_show_depth_limit() {
    let nested = |count: usize| {
        format!("#let f(n) = if n == 0 [x] else {{ context f(n - 1) }}\n#f({count})")
    };
    assert_eq!(shown_reference_text(nested(64)), "x");
    assert_eq!(show_depth_error(&nested(65)), "f(n - 1)");
}

#[test]
fn products_inside_a_shown_copy_of_an_occurrence_keep_their_text() {
    for (program, expected) in [
        (
            "#show heading: it => [y#it]\n#show strong: it => context [x#it]\n= A *b*",
            "yAxb",
        ),
        ("#show heading: it => [y#it]\n#show strong: it => context [x]\n= A *b*", "yAx"),
        (
            "#show heading: it => [y#it]\n#show link: it => context [x#it]\n\
             = A #link(\"q\")[b]",
            "yAxb",
        ),
        (
            "#show heading: set text(red)\n#show strong: it => context [x#it]\n= A *b*",
            "Axb",
        ),
        ("#show emph: it => [y#it]\n#show strong: it => context [x#it]\n_A *b*_", "yAxb"),
        ("#show list: it => context [x #it]\n- a\n  - c", "x•ax‣c"),
        (
            "#show heading: it => [y#it]\n#show strong: it => [x#it]\n= A *b*\n\
             #context query(strong).len()",
            "yAxb1",
        ),
    ] {
        assert_eq!(shown_reference_text(program.into()), expected, "{program}");
    }
}

#[test]
fn descendants_of_a_shown_element_count_once_per_copy() {
    let count = "\n#context [c#counter(\"c\").get().first()]";
    for (program, expected) in [
        ("#show heading: it => [#it #it]\n= A #counter(\"c\").step()", "AAc2"),
        ("#show heading: it => [#it #it #it]\n= A #counter(\"c\").step()", "AAAc3"),
        ("#show heading: it => [x]\n= A #counter(\"c\").step()", "xc0"),
        ("#show heading: it => [#it.body #it.body]\n= A #counter(\"c\").step()", "AAc2"),
        ("#show heading: it => [#it]\n= A #counter(\"c\").step()", "Ac1"),
        ("#show strong: it => [#it #it]\n*A #counter(\"c\").step()*", "AAc2"),
        ("#show heading: it => [#it #it]\n= A #context counter(\"c\").step()", "AAc2"),
        (
            "#show heading: it => [#it #it]\n#show strong: it => [x#counter(\"c\").step()#it]\n\
             = A *b*",
            "AxbAxbc2",
        ),
    ] {
        let program = format!("{program}{count}");
        assert_eq!(shown_reference_text(program.clone()), expected, "{program}");
    }
    for (program, expected) in [
        ("#show heading: it => [#it #it]\n= A #metadata(\"m\")\n#context query(metadata).len()", "AA2"),
        ("#show heading: it => [#it #it]\n= A *b*\n#context query(strong).len()", "AbAb2"),
        (
            "#show heading: it => [#it #it]\n= A #state(\"s\").update(x => x + 1)\n\
             #context state(\"s\", 0).get()",
            "AA2",
        ),
        ("#show heading: it => [#it #it]\n= A #footnote[f]", "A1A21f2f"),
        ("#show heading: it => [#it #it]\n= A <a>\n#context query(<a>).len()", "AA1"),
    ] {
        assert_eq!(shown_reference_text(program.into()), expected, "{program}");
    }
}

#[test]
fn copies_of_a_shown_outline_entry_keep_the_default_entry() {
    for (rule, body, expected) in [
        ("it => [x #it]", "= A", "ContentsxA1A"),
        ("it => [y#it]", "= A", "ContentsyA1A"),
        ("it => block(it)", "= A", "ContentsA1A"),
        ("it => [#it #it]", "= A", "ContentsA1A1A"),
        ("it => context it", "= A", "ContentsA1A"),
        ("it => context [x #it]", "= A", "ContentsxA1A"),
        ("it => context [x #it]", "= A\n= B", "ContentsxA1xB1AB"),
        ("it => context [#it.level #it]", "= A\n== B", "Contents1A12B1AB"),
        ("it => context [#here().page() #it]", "#pagebreak()\n= A", "Contents1A2A"),
        ("it => context [x]", "= A", "ContentsxA"),
    ] {
        let program = format!("#show outline.entry: {rule}\n#outline()\n{body}");
        let text: String = shown_reference_text(program.clone())
            .chars()
            .filter(|c| *c != '.' && *c != '\u{2060}')
            .collect();
        assert_eq!(text, expected, "{program}");
    }
}

fn figure_outline_text(program: &str) -> String {
    let world = crate::world::SystemWorld::for_stdin(".", program.to_string());
    let source = world.source(world.main()).unwrap();
    let (doc, _) = compile_to_paged_document_full_error(
        &world,
        &source,
        false,
        &mut Timings::default(),
    );
    doc.unwrap_or_else(|errors| panic!("{program}: {errors:?}"))
        .plain_text()
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '\u{2060}')
        .collect()
}

#[test]
fn figure_outlines_run_entry_contexts_as_vanilla_does() {
    let svg = r#"image(bytes("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"10\" height=\"10\"><rect width=\"10\" height=\"10\"/></svg>"))"#;
    let svg_outline = format!(
        "#set page(numbering: \"1\")\n#outline(target: figure.where(kind: image))\n#figure({svg}, caption: [I])"
    );
    for (program, expected) in [
        (
            "#show outline.entry: it => context [x]\n#outline(target: figure)\n#figure([F], caption: [C])".to_string(),
            "ContentsxFFigure1:C",
        ),
        (
            "#show outline.entry: it => context [x #it]\n#outline(target: figure)\n#figure([F], caption: [C])".to_string(),
            "ContentsxFigure1C1FFigure1:C",
        ),
        (
            "#show outline.entry: it => context [x#counter(page).get().first()]\n#outline(target: figure.where(kind: table))\n#figure(table[a], caption: [T])\n#figure(raw(\"r\"), caption: [R], kind: raw)".to_string(),
            "Contentsx1aTable1:TrListing1:R",
        ),
        (
            "#show outline.entry: it => context [y #it]\n#outline(target: figure)\n#figure([F], caption: [C])\n#pagebreak()\n#figure(table[a], caption: [T])".to_string(),
            "ContentsyFigure1C1yTable1T2FFigure1:CaTable1:T",
        ),
        (svg_outline, "ContentsFigure1I1Figure1:I"),
    ] {
        let text: String = figure_outline_text(&program).replace('.', "");
        assert_eq!(text, expected, "{program}");
    }
}

#[test]
fn figure_outlines_realize_entries_as_vanilla_does() {
    let none = "#set outline.entry(fill: none)\n";
    let fig = "#figure([F], caption: [C])";
    for (program, expected) in [
        (format!("{none}#outline(target: figure)\n{fig}"), "ContentsFigure1C1FFigure1:C"),
        (
            format!("{none}#show outline.entry: it => [x #it]\n#outline(target: figure)\n{fig}"),
            "ContentsxFigure1C1FFigure1:C",
        ),
        // A context product runs where the physical channel is selected (here
        // by page numbering); see the limits in the owning L0.
        (
            format!(
                "#set page(numbering: \"1\")\n{none}\
                 #show outline.entry: it => context [x #it]\n\
                 #outline(target: figure)\n{fig}"
            ),
            "ContentsxFigure1C1FFigure1:C",
        ),
        (
            format!(
                "#show outline.entry: it => [(#it.body())]\n#outline(target: figure)\n\
                 {fig}\n#figure([G])"
            ),
            "Contents(C)()FFigure1:CG",
        ),
        (
            format!("#set text(lang: \"pt\")\n{none}#outline(target: figure)\n{fig}"),
            "SumárioFigura1C1FFigura1:C",
        ),
        (
            format!(
                "#set heading(numbering: \"1.\")\n{none}#outline(target: figure)\n= H\n\
                 {fig}\n#figure(table[a], caption: [T])\n\
                 #figure([I], caption: [I])"
            ),
            "ContentsFigure1C1Table1T1Figure2I11.HFFigure1:CaTable1:TIFigure2:I",
        ),
        (
            format!(
                "{none}#outline(target: figure.where(kind: table))\n\
                 #figure(table[a], caption: [T])\n{fig}"
            ),
            "ContentsTable1T1aTable1:TFFigure1:C",
        ),
        (
            format!(
                "{none}#outline(target: figure.where(kind: image))\n\
                 #figure([I], caption: [I])\n#figure(table[a], caption: [T])\n{fig}"
            ),
            "ContentsFigure1I1Figure2C1IFigure1:IaTable1:TFFigure2:C",
        ),
        (
            format!(
                "#show outline.entry: it => \
                 [#it.prefix()/#it.body()/#it.page()/#it.level/#it.element.kind;]\n\
                 #outline(target: figure)\n{fig}\n#figure(table[a], caption: [T])"
            ),
            "ContentsFigure1/C/1/1/imageTable1/T/1/1/tableFFigure1:CaTable1:T",
        ),
    ] {
        assert_eq!(figure_outline_text(&program), expected, "{program}");
    }
    // The caption of a figure without supplement is a separate debt.
    let text = figure_outline_text(&format!(
        "{none}#outline(target: figure)\n#figure([F], caption: [C], outlined: false)\n\
         #figure([G], caption: [D], numbering: none)\n#figure([H], numbering: none)\n\
         #figure([K], caption: [E], numbering: \"a\", supplement: [Fig.])\n\
         #figure([L], caption: [E2], supplement: none)"
    ));
    assert!(text.starts_with("ContentsD1Fig.bE13E21FFigure1:C"), "{text}");
    // Function numbering of the caption itself is a separate debt.
    let text = figure_outline_text(&format!(
        "{none}#set figure(numbering: n => [(#n)])\n#outline(target: figure)\n{fig}\n\
         #pagebreak()\n#figure([G], caption: [D])"
    ));
    assert!(text.starts_with("ContentsFigure(1)C1Figure(2)D2"), "{text}");
    // The default fill spans the line, as for heading entries. Its order
    // relative to the page number is a separate debt of multi-word prefixes.
    let text =
        figure_outline_text(&format!("#outline(target: figure, title: [Figs])\n{fig}"));
    assert!(text.starts_with("FigsFigure1C"), "{text}");
    assert!(text.matches('.').count() > 20, "{text}");
}

#[test]
fn figure_counter_snapshots_reach_physical_layout_for_every_kind() {
    // Each program selects the physical channel. Vanilla's body text without
    // whitespace; page marginals are outside `plain_text`.
    let numbered = "#set page(numbering: \"1\")\n";
    let table = "#figure(table[a], caption: [T])";
    for (program, expected) in [
        (format!("{numbered}{table}"), "aTable1:T"),
        (format!("{numbered}= H\n{table}"), "HaTable1:T"),
        (
            format!("#set outline.entry(fill: none)\n#outline()\n= H\n{table}"),
            "ContentsH1HaTable1:T",
        ),
        (format!("{numbered}#figure(raw(\"x\"), caption: [R])"), "xListing1:R"),
        (
            format!("{numbered}#figure(table[a], caption: [T], kind: \"x\", supplement: [X])"),
            "aX1:T",
        ),
        (
            format!(
                "#set page(header: context counter(figure.where(kind: table)).display())\n\
                 {table}\n#pagebreak()\n#figure(table[b], caption: [U])"
            ),
            "aTable1:TbTable2:U",
        ),
        (
            format!(
                "{numbered}{table}\n#figure([F], caption: [C])\nSee @t.\n\
                 #figure(table[c], caption: [V]) <t>"
            ),
            "aTable1:TFFigure1:CSeeTable2.cTable2:V",
        ),
    ] {
        assert_eq!(figure_outline_text(&program), expected, "{program}");
    }
}

mod entries_need_a_location_package {
    use super::*;

    fn errors(source: &str) -> Vec<String> {
        let world = mock_world(source);
        let mut timings = Timings::default();
        let (result, _) = compile_to_paged_document_full_error(
            &world,
            &world.source,
            false,
            &mut timings,
        );
        match result {
            Ok(_) => Vec::new(),
            Err(errors) => errors
                .iter()
                .flat_map(|error| {
                    let at = world
                        .source
                        .span_byte_range(error.span)
                        .and_then(|range| source.get(range))
                        .unwrap_or("detached");
                    std::iter::once(format!("{} at {at}", error.described())).chain(
                        error
                            .described_hints()
                            .into_iter()
                            .map(|hint| format!("hint {hint}")),
                    )
                })
                .collect(),
        }
    }

    fn check(source: &str, expected: &[&str]) {
        assert_eq!(errors(source), expected, "{source}");
    }

    #[test]
    fn shown_entries_without_a_location_are_refused() {
        check(
            "#outline.entry(1, [Hello])",
            &["CannotOutline(text) at outline.entry(1, [Hello])"],
        );
        for (element, name) in [
            ("heading[Hello]", "heading"),
            ("figure([a], caption: [c])", "figure"),
            ("math.equation(block: true, $x$)", "equation"),
        ] {
            let call = format!("outline.entry(1, {element})");
            check(
                &format!("#set heading(numbering: \"1.\")\n#{call}"),
                &[
                    &format!("ElementMustHaveLocation({name}) at {call}"),
                    "hint TryShowRuleOutlineEntry",
                ],
            );
        }
        check(
            "HI#footnote.entry(clearance: 2.5em)[There]",
            &[
                "FootnoteEntryMustHaveLocation at footnote.entry(clearance: 2.5em)[There]",
                "hint TryQueryOrShowRuleFootnote",
            ],
        );
        check(
            "#footnote.entry(footnote[x])",
            &[
                "FootnoteEntryMustHaveLocation at footnote.entry(footnote[x])",
                "hint TryQueryOrShowRuleFootnote",
            ],
        );
    }

    #[test]
    fn located_or_replaced_entries_are_accepted() {
        check("#outline()\n= H\n#figure([a], caption: [c])", &[]);
        check("#show footnote: it => footnote.entry(it)\nA#footnote[x]", &[]);
        check(
            "#show outline.entry: it => [X]\n#outline.entry(1, heading[Hello])\n#outline.entry(1, [Hello])",
            &[],
        );
        check("#show footnote.entry: it => [X]\n#footnote.entry[There]", &[]);
        check(
            "#show outline.entry: it => it.indented(it.prefix(), it.inner())\n#outline()\n= H",
            &[],
        );
    }
}

mod page_rules_in_containers_package {
    use super::*;

    fn errors(source: &str) -> Vec<String> {
        let world = mock_world(source);
        let mut timings = Timings::default();
        let (result, _) = compile_to_paged_document_full_error(
            &world,
            &world.source,
            false,
            &mut timings,
        );
        match result {
            Ok(_) => Vec::new(),
            Err(errors) => errors
                .iter()
                .flat_map(|error| {
                    let at = world
                        .source
                        .span_byte_range(error.span)
                        .and_then(|range| source.get(range))
                        .unwrap_or("detached");
                    std::iter::once(format!("{} at {at}", error.described())).chain(
                        error
                            .described_hints()
                            .into_iter()
                            .map(|hint| format!("hint {hint}")),
                    )
                })
                .collect(),
        }
    }

    fn check(source: &str, expected: &[&str]) {
        assert_eq!(errors(source), expected, "{source}");
    }

    #[test]
    fn page_rules_and_breaks_inside_containers_are_refused() {
        let rule = "set page(width: 100pt)";
        for container in ["box", "block", "figure", "table", "place(top)", "rect"] {
            check(
                &format!("#{container}[#{rule}]"),
                &[&format!("PageConfigInContainer at {rule}")],
            );
        }
        check(
            "#box[\n  #set page(\"a4\")\n]",
            &["PageConfigInContainer at set page(\"a4\")"],
        );
        check(
            "#let f() = { set page(width: 100pt) }\n#box[#f()]",
            &[&format!("PageConfigInContainer at {rule}")],
        );
        for (container, call) in [
            ("box", "pagebreak()"),
            ("block", "pagebreak(weak: true)"),
            ("place(top)", "pagebreak()"),
            ("rect", "pagebreak()"),
            ("list", "pagebreak()"),
        ] {
            check(
                &format!("#{container}[#{call}]"),
                &[&format!("PagebreakInContainer at [#{call}]"), "hint TryColbreak"],
            );
        }
        check(
            "#columns(2)[#pagebreak()]",
            &["PagebreakInContainer at detached", "hint TryColbreak"],
        );
        check(
            "#block[#page[x]]",
            &["PagebreakInContainer at detached", "hint TryColbreak"],
        );
    }

    #[test]
    fn document_format_needs_the_bundle_target() {
        check(
            "#set document(format: \"html\")",
            &["DocumentFormatOnlyInBundle at set document(format: \"html\")"],
        );
    }

    #[test]
    fn page_rules_outside_containers_are_accepted() {
        for source in [
            "#set page(width: 100pt)\nA",
            "A\n#pagebreak()\nB",
            "#page[x]",
            "#[#set page(width: 100pt)\nA]",
            "#[#pagebreak()]\nA",
            "#align(center)[#pagebreak()]",
            "#hide[#pagebreak()]",
            "#strong[#set page(width: 100pt)]",
            "#text(blue)[#pagebreak()]",
            "#context { set page(width: 100pt); [A] }",
            "#show: body => { set page(width: 100pt); body }\nA",
            "#set document(title: [T])\n#block[#set text(red)]",
            "#set page(columns: 2)\nA\n#colbreak()\nB\n#pagebreak()\nC\n#page[D]",
        ] {
            check(source, &[]);
        }
    }
}

#[cfg(test)]
mod foreign_table_items_package {
    use super::*;

    fn errors(source: &str) -> Vec<String> {
        let world = mock_world(source);
        let mut timings = Timings::default();
        let (result, _) = compile_to_paged_document_full_error(
            &world,
            &world.source,
            false,
            &mut timings,
        );
        match result {
            Ok(_) => Vec::new(),
            Err(errors) => errors
                .iter()
                .flat_map(|error| {
                    let at = world
                        .source
                        .span_byte_range(error.span)
                        .and_then(|range| source.get(range))
                        .unwrap_or("detached");
                    std::iter::once(format!("{} at {at}", error.described())).chain(
                        error
                            .described_hints()
                            .into_iter()
                            .map(|hint| format!("hint {hint}")),
                    )
                })
                .collect(),
        }
    }

    fn check(source: &str, expected: &[&str]) {
        assert_eq!(errors(source), expected, "{source}");
    }

    #[test]
    fn grid_items_are_refused_by_tables() {
        for (item, key, hint) in [
            ("grid.cell[a]", "GridCellAsTableCell", "table.cell"),
            ("grid.hline()", "GridHlineAsTableLine", "table.hline"),
            ("grid.vline()", "GridVlineAsTableLine", "table.vline"),
            ("grid.header[a]", "GridHeaderAsTableHeader", "table.header"),
            ("grid.footer[a]", "GridFooterAsTableFooter", "table.footer"),
        ] {
            check(
                &format!("#table([x], {item})"),
                &[
                    &format!("{key} at {item}"),
                    &format!("hint UseCommandInstead({hint})"),
                ],
            );
        }
        for group in ["table.header", "table.footer"] {
            for (item, key, hint) in [
                ("grid.cell[a]", "GridCellAsTableCell", "table.cell"),
                ("grid.hline()", "GridHlineAsTableLine", "table.hline"),
                ("grid.vline()", "GridVlineAsTableLine", "table.vline"),
            ] {
                check(
                    &format!("#table({group}([x], {item}))"),
                    &[
                        &format!("{key} at {item}"),
                        &format!("hint UseCommandInstead({hint})"),
                    ],
                );
            }
        }
        check(
            "#let c = grid.cell[x]\n#table(c)",
            &["GridCellAsTableCell at c", "hint UseCommandInstead(table.cell)"],
        );
    }

    #[test]
    fn table_items_are_refused_by_grid_headers_and_footers() {
        for group in ["grid.header", "grid.footer"] {
            for (item, key, hint) in [
                ("table.cell[a]", "TableCellAsGridCell", "grid.cell"),
                ("table.hline()", "TableHlineAsGridLine", "grid.hline"),
                ("table.vline()", "TableVlineAsGridLine", "grid.vline"),
            ] {
                check(
                    &format!("#grid({group}([x], {item}))"),
                    &[
                        &format!("{key} at {item}"),
                        &format!("hint UseCommandInstead({hint})"),
                    ],
                );
            }
        }
    }

    #[test]
    fn items_of_the_own_kind_are_accepted() {
        for source in [
            "#table(columns: 2, table.header(table.cell[a], [b]), table.hline(), table.cell[c], [d], table.vline(), table.footer([e], table.cell[f]))",
            "#grid(columns: 2, grid.header(grid.cell[a], [b]), grid.hline(), grid.cell[c], [d], grid.vline(), grid.footer([e], grid.cell[f]))",
            "#table(\"x\", [y])",
        ] {
            check(source, &[]);
        }
    }
}

#[cfg(test)]
mod infinite_shapes_package {
    use super::*;

    fn errors(source: &str) -> Vec<String> {
        let world = mock_world(source);
        let mut timings = Timings::default();
        let (result, _) = compile_to_paged_document_full_error(
            &world,
            &world.source,
            false,
            &mut timings,
        );
        match result {
            Ok(_) => Vec::new(),
            Err(errors) => errors
                .iter()
                .flat_map(|error| {
                    let at = world
                        .source
                        .span_byte_range(error.span)
                        .and_then(|range| source.get(range))
                        .unwrap_or("detached");
                    std::iter::once(format!("{} at {at}", error.described())).chain(
                        error
                            .described_hints()
                            .into_iter()
                            .map(|hint| format!("hint {hint}")),
                    )
                })
                .collect(),
        }
    }

    fn check(source: &str, expected: &[&str]) {
        assert_eq!(errors(source), expected, "{source}");
    }

    fn keys(source: &str) -> Vec<String> {
        errors(source)
            .into_iter()
            .map(|error| error.split(" at ").next().unwrap_or_default().to_owned())
            .collect()
    }

    #[test]
    fn shown_shapes_of_infinite_size_are_refused() {
        for (source, key) in [
            ("#line(length: float.inf * 1pt)", "LineInfiniteLength"),
            (
                "#line(start: (0pt, 0pt), end: (float.inf * 1pt, 0pt))",
                "LineInfiniteLength",
            ),
            ("#line(end: (10pt, float.inf * 1pt))", "LineInfiniteLength"),
            ("#line(angle: 90deg, length: float.inf * 1pt)", "LineInfiniteLength"),
            ("#line(length: 100% + float.inf * 1pt)", "LineInfiniteLength"),
            ("#box(line(length: float.inf * 1pt))", "LineInfiniteLength"),
            ("#polygon((0pt, 0pt), (0pt, float.inf * 1pt))", "PolygonInfiniteSize"),
            ("#polygon((0pt, 0pt), (50%, float.inf * 1pt))", "PolygonInfiniteSize"),
            (
                "#curve(curve.move((0pt, 0pt)), curve.line((float.inf * 1pt, 0pt)))",
                "CurveInfiniteSize",
            ),
        ] {
            assert_eq!(keys(source), [key], "{source}");
        }
    }

    #[test]
    fn unshown_or_finite_shapes_are_accepted() {
        for source in [
            "#let p = polygon((0pt, 0pt), (0pt, float.inf * 1pt))\nok",
            "#let c = curve(curve.move((0pt, 0pt)), curve.line((float.inf * 1pt, 0pt)))\nok",
            "#let l = line(length: float.inf * 1pt)\nok",
            "#show line: [L]\n#line(length: float.inf * 1pt)",
            "#line(length: -float.inf * 1pt)",
            "#line(start: (float.nan * 1pt, 0pt))",
            "#rect(width: float.inf * 1pt)",
            "#line(length: 2cm)\n#polygon((0pt, 0pt), (1cm, 1cm), (0pt, 1cm))",
        ] {
            check(source, &[]);
        }
    }
}

#[cfg(test)]
mod spot_fallback_package {
    use super::*;

    fn errors(source: &str, names: &[PdfStandard]) -> Vec<String> {
        let standard = (!names.is_empty()).then(|| standards(names));
        match p1480_compile_with_standard(source, standard) {
            Ok(_) => Vec::new(),
            Err(errors) => errors
                .iter()
                .flat_map(|error| {
                    std::iter::once(error.described()).chain(
                        error
                            .described_hints()
                            .into_iter()
                            .map(|hint| format!("hint {hint}")),
                    )
                })
                .collect(),
        }
    }

    const CONFLICT: &str = "#rect(fill: color.spot(\"PANTONE 185 C\", teal).tint(100%))\n#rect(fill: color.spot(\"PANTONE 185 C\", yellow).tint(100%))";

    #[test]
    fn distinct_fallbacks_are_refused_from_pdf_a_2() {
        for standard in [PdfStandard::A2b, PdfStandard::A3b, PdfStandard::A4] {
            assert_eq!(
                errors(CONFLICT, &[standard]),
                [
                    "SpotColorantDistinctFallbacks(\"PANTONE 185 C\")",
                    "hint DefineSpotColorantOnce"
                ],
                "{standard:?}"
            );
        }
        for source in [
            "#text(fill: color.spot(\"P\", teal).tint(100%))[a] #text(fill: color.spot(\"P\", red).tint(100%))[b]",
            "#rect(fill: color.spot(\"P\", teal).tint(100%))\n#page[#rect(fill: color.spot(\"P\", teal.lighten(1%)).tint(100%))]",
            "#rect(fill: color.spot(\"P\", rgb(\"#008080\")).tint(100%))\n#rect(fill: color.spot(\"P\", teal).tint(100%))",
        ] {
            assert_eq!(errors(source, &[PdfStandard::A2b]).len(), 2, "{source}");
        }
    }

    #[test]
    fn consistent_fallbacks_and_other_standards_are_accepted() {
        for standard in [&[][..], &[PdfStandard::A1b], &[PdfStandard::V1_7]] {
            assert!(errors(CONFLICT, standard).is_empty(), "{standard:?}");
        }
        for source in [
            "#rect(fill: color.spot(\"P\", teal).tint(100%))\n#rect(fill: color.spot(\"P\", teal).tint(50%))",
            "#rect(fill: color.spot(\"P\", teal).tint(100%))\n#rect(fill: color.spot(\"Q\", yellow).tint(100%))",
            "#rect(fill: color.spot(\"P\", teal).tint(100%))\n#rect(fill: color.spot(\"P\", oklab(teal)).tint(100%))",
            "#let a = color.spot(\"P\", teal).tint(100%)\n#let b = color.spot(\"P\", yellow).tint(100%)\nok",
        ] {
            assert!(errors(source, &[PdfStandard::A2b]).is_empty(), "{source}");
        }
    }
}

#[cfg(test)]
mod cite_without_bibliography_package {
    use super::*;

    fn errors(source: &str) -> Vec<String> {
        let world = mock_world(source);
        let mut timings = Timings::default();
        let (result, _) = compile_to_paged_document_full_error(
            &world,
            &world.source,
            false,
            &mut timings,
        );
        match result {
            Ok(_) => Vec::new(),
            Err(errors) => errors
                .iter()
                .map(|error| {
                    let at = world
                        .source
                        .span_byte_range(error.span)
                        .and_then(|range| source.get(range))
                        .unwrap_or("detached");
                    format!("{} at {at}", error.described())
                })
                .collect(),
        }
    }

    const BIB: &str = "#bibliography(bytes(\"@article{netwok, title={Netwok}, author={Doe, John}, year={2020}, journal={J}}\"))";

    #[test]
    fn shown_citations_without_a_bibliography_are_refused() {
        for source in [
            "#cite(<something>)",
            "= A <x>\n#cite(<x>)",
            "#box[#cite(<netwok>)]",
            "#hide(cite(<netwok>))",
            "#footnote(cite(<netwok>))",
            "#set page(header: cite(<netwok>))\nA",
        ] {
            let expected = if source.contains("something") {
                "CiteWithoutBibliography at cite(<something>)"
            } else if source.contains("<x>") {
                "CiteWithoutBibliography at cite(<x>)"
            } else {
                "CiteWithoutBibliography at cite(<netwok>)"
            };
            assert_eq!(errors(source), [expected], "{source}");
        }
        assert_eq!(
            errors("#show cite: it => it\n#cite(<netwok>)"),
            ["CiteWithoutBibliography at it"]
        );
    }

    #[test]
    fn a_key_missing_from_the_bibliography_is_refused() {
        let one = format!("#cite(<nokey>)\n{BIB}");
        assert_eq!(errors(&one), ["CiteKeyNotInBibliography(nokey) at cite(<nokey>)"]);
        let two = format!("#cite(<nokey>)\n{BIB}\n{BIB}");
        assert_eq!(errors(&two), ["CiteKeyNotInAnyBibliography(nokey) at cite(<nokey>)"]);
    }

    #[test]
    fn stored_replaced_and_covered_citations_compile() {
        for source in [
            "#let c = cite(<x>)\nHello".to_owned(),
            "#show cite: it => [X]\n#cite(<netwok>)".to_owned(),
            format!("#cite(<netwok>)\n{BIB}"),
            format!("#cite(<netwok>)\n{BIB}\n{BIB}"),
            format!("@netwok\n{BIB}"),
        ] {
            assert_eq!(errors(&source), Vec::<String>::new(), "{source}");
        }
    }
}

#[cfg(test)]
mod context_in_math_package {
    use super::*;

    fn compile(source: &str) -> Result<String, Vec<String>> {
        let world = mock_world(source);
        let mut timings = Timings::default();
        let (result, _) = compile_to_paged_document_full_error(
            &world,
            &world.source,
            false,
            &mut timings,
        );
        result
            .map(|doc| doc.plain_text().split_whitespace().collect())
            .map_err(|errors| {
                errors
                    .iter()
                    .map(|error| {
                        let at = world
                            .source
                            .span_byte_range(error.span)
                            .and_then(|range| source.get(range))
                            .unwrap_or("detached");
                        format!("{} at {at}", error.described())
                    })
                    .collect()
            })
    }

    #[test]
    fn context_inside_math_structures_is_shown() {
        for source in [
            "$ frac(#context [Q], 2) $",
            "$ sqrt(#context [Q]) $",
            "$ A_#context [Q] $",
            "$ attach(A, t: #context [Q]) $",
            "$ vec(#context [Q], 1) $",
            "$ lr(( #context [Q] )) $",
            "$ abs(#context [Q]) $",
            "$ cancel(#context [Q]) $",
            "$ op(#context [Q]) $",
            "$ underbrace(#context [Q], 1) $",
            "$ mat(#context [Q]) $",
            "$ x #context [Q] $",
        ] {
            let text =
                compile(source).unwrap_or_else(|errors| panic!("{source}: {errors:?}"));
            assert!(text.contains('Q'), "{source}: {text}");
        }
    }

    #[test]
    fn errors_of_context_inside_math_structures_are_reported() {
        for source in [
            "$ attach(A, t: #context oops) $",
            "$ frac(#context oops, 2) $",
            "$ sqrt(#context oops) $",
        ] {
            assert_eq!(
                compile(source).unwrap_err(),
                ["UnknownVariable(oops) at oops"],
                "{source}"
            );
        }
    }

    #[test]
    fn counters_inside_math_structures_are_counted() {
        let text = compile(
            "#let c = counter(\"c\")\n$ frac(#c.step(), 2) $\n#context c.get().first()",
        )
        .unwrap();
        assert!(text.ends_with('1'), "{text}");
    }
}

#[cfg(test)]
mod located_show_recipe_package {
    use super::*;

    fn compile(source: &str) -> Result<String, Vec<String>> {
        let world = mock_world(source);
        let mut timings = Timings::default();
        let (result, _) = compile_to_paged_document_full_error(
            &world,
            &world.source,
            false,
            &mut timings,
        );
        result
            .map(|doc| doc.plain_text().split_whitespace().collect())
            .map_err(|errors| errors.iter().map(|error| error.described()).collect())
    }

    #[test]
    fn show_rules_of_the_recipe_reach_the_located_element() {
        for (source, expected) in [
            ("#show heading: it => { show \"a\": \"b\"; it }\n= a1", "b1"),
            ("#show figure: it => { show \"a\": \"b\"; it }\n#figure([a2])", "b2"),
            (
                "#show heading: it => { show \"a\": \"b\"; set text(blue); it }\n= a3",
                "b3",
            ),
            ("#show heading: it => { [p]; show \"a\": \"b\"; it }\n= a4", "pb4"),
        ] {
            assert_eq!(compile(source).unwrap(), expected, "{source}");
        }
    }

    #[test]
    fn located_elements_keep_their_identity() {
        let text = compile(
            "#set heading(numbering: \"1.\")\n\
             #show heading: it => { show \"a\": \"b\"; it }\n\
             = a1 <h1>\n= a2\n\
             #show figure: it => { show \"c\": \"d\"; it }\n\
             #figure([c3], caption: [k]) <f1>\n\
             #context query(heading).len() #context query(figure).len()\n\
             @h1 @f1",
        )
        .unwrap();
        assert_eq!(text, "1.b12.b2d3Figure1:k21Section1Figure1");
    }

    #[test]
    fn a_located_element_is_a_show_transformation() {
        assert_eq!(
            compile("#show heading: it => { show \"Q\": it; [xQy] }\n= a").unwrap(),
            "xay"
        );
    }
}

#[cfg(test)]
mod show_guard_instance_package {
    use super::*;

    fn compile(source: &str) -> Result<String, Vec<String>> {
        let world = mock_world(source);
        let mut timings = Timings::default();
        let (result, _) = compile_to_paged_document_full_error(
            &world,
            &world.source,
            false,
            &mut timings,
        );
        result
            .map(|doc| doc.plain_text().split_whitespace().collect())
            .map_err(|errors| errors.iter().map(|error| error.described()).collect())
    }

    #[test]
    fn elements_inside_the_shown_element_follow_the_rule() {
        for (source, expected) in [
            ("#show rect: it => [X#it]\n#rect(rect())", "XX"),
            ("#show box: it => [X#it]\n#box(box[a])", "XXa"),
            ("#show table.cell: it => table(columns: 1, it)\n#table.cell[a]", "a"),
        ] {
            assert_eq!(compile(source).unwrap(), expected, "{source}");
        }
    }

    #[test]
    fn a_rule_matching_inside_its_own_product_exceeds_the_depth() {
        for source in [
            "#show math.equation: it => {\n  show rect: it\n  it\n}\n$ cancel(std.rect()) $",
            "#show math.equation: it => {\n  show rect: it\n  it\n}\n$ frac(std.rect(), 2) $",
            "#show math.equation: it => {\n  show rect: it\n  it\n}\n$ std.rect() $",
            "#show figure: it => {\n  show rect: it\n  it\n}\n#figure(rect())",
            "#show heading: it => {\n  show rect: it\n  it\n}\n= a #box(rect())",
        ] {
            let errors = compile(source).unwrap_err();
            assert!(errors.iter().any(|e| e == "MaxShowRuleDepth"), "{source}: {errors:?}");
        }
    }
}

#[cfg(test)]
mod par_regrouping_package {
    use super::*;

    fn compile(source: &str) -> Result<String, Vec<String>> {
        let world = mock_world(source);
        let mut timings = Timings::default();
        let (result, _) = compile_to_paged_document_full_error(
            &world,
            &world.source,
            false,
            &mut timings,
        );
        result
            .map(|doc| doc.plain_text().split_whitespace().collect())
            .map_err(|errors| errors.iter().map(|error| error.described()).collect())
    }

    #[test]
    fn an_inline_paragraph_product_is_grouped_again() {
        for source in [
            "#show par: box\n\nHello\n\nWorld",
            "#show par: it => box(it)\nHello",
            "#show par: it => it.body\nHello",
            "#show par: it => strong(it.body)\nHello",
            "#show par: it => link(\"a\", it.body)\nHello",
            "#show par: [x]\nHello",
            "#show par: it => $x$\nHello",
            "#show par: it => h(1pt)\nHello",
        ] {
            assert_eq!(compile(source).unwrap_err(), ["MaxGroupingDepth"], "{source}");
        }
    }

    #[test]
    fn a_block_or_empty_paragraph_product_is_kept() {
        for (source, expected) in [
            ("#show par: it => block(it)\nHello", "Hello"),
            ("#show par: it => text(red, it)\nHello", "Hello"),
            ("#show par: it => strong(it)\nHello", "Hello"),
            ("#show par: it => $ x $\nHello", "𝑥"),
            ("#show par: it => none\nHello", ""),
            ("#show par: it => [#metadata(1)]\nHello", ""),
            ("#show par: box\n- a\n- b", "•a•b"),
        ] {
            assert_eq!(compile(source).unwrap(), expected, "{source}");
        }
    }
}

mod document_in_container_package {
    use super::*;

    fn located(world: &MockWorld, errors: &[SourceDiagnostic]) -> Vec<(String, String)> {
        errors
            .iter()
            .map(|error| {
                let text = world
                    .source
                    .span_byte_range(error.span)
                    .and_then(|range| world.source.text().get(range))
                    .unwrap_or("detached")
                    .to_string();
                (error.described(), text)
            })
            .collect()
    }

    fn compile(source: &str) -> Result<Option<String>, Vec<(String, String)>> {
        let world = mock_world(source);
        let mut timings = Timings::default();
        let (result, _) = compile_to_paged_document_full_error(
            &world,
            &world.source,
            false,
            &mut timings,
        );
        result
            .map(|doc| doc.document_info.title.map(|title| title.to_string()))
            .map_err(|errors| located(&world, &errors))
    }

    fn compile_html(source: &str) -> Result<String, Vec<(String, String)>> {
        let world = mock_world(source);
        let (result, _) = compile_to_html_string_with_features_and_serialization(
            &world,
            &world.source,
            typst_core::entities::compiler_features::Features::html(),
            crate::export::HtmlSerializationMode::Crystalline,
        );
        result.map_err(|errors| located(&world, &errors))
    }

    const RULE: &str = "set document(title: [A])";

    #[test]
    fn a_document_rule_inside_a_container_fails_at_the_rule() {
        for wrapper in [
            "#box[\n#R\n]",
            "#block[\n#R\n]",
            "#figure[\n#R\n]",
            "#figure(caption: [\n#R\n])[x]",
            "#footnote[\n#R\n]",
            "#table[\n#R\n]",
            "#grid[\n#R\n]",
            "#stack[\n#R\n]",
            "#place[\n#R\n]",
            "#pad[\n#R\n]",
            "#move(dx: 1pt)[\n#R\n]",
            "#rotate(10deg)[\n#R\n]",
            "#repeat[\n#R\n]",
            "#columns(2)[\n#R\n]",
            "#rect[\n#R\n]",
            "#heading[\n#R\n x]",
            "#list[\n#R\n x]",
            "#enum[\n#R\n x]",
            "#quote(block: true)[\n#R\n x]",
            "$ #[\n#R\n] x $",
            "#let f = [\n#R\n]\n#box(f)",
            "#show: it => box(it)\n#R\nx",
            "#show: it => block(it)\n#R\nx",
            "#show heading: it => block(it.body)\n#heading[\n#R\n x]",
            "#set document(title: [B])\n#box[\n#R\n]",
        ] {
            let source = wrapper.replace('R', RULE);
            assert_eq!(
                compile(&source).unwrap_err(),
                [("DocumentRuleInContainer".to_string(), RULE.to_string())],
                "{source}"
            );
        }
    }

    #[test]
    fn a_show_set_document_rule_inside_a_container_fails_at_the_rule() {
        for (source, rule) in [
            ("#box[\n#show: set document(title: [A])\nx]", "set document(title: [A])"),
            (
                "#box[\n#show heading: set document(title: [A])\n= H\n]",
                "set document(title: [A])",
            ),
            (
                "#box[\n#set document(title: [A]) if true\n]",
                "set document(title: [A]) if true",
            ),
        ] {
            assert_eq!(
                compile(source).unwrap_err(),
                [("DocumentRuleInContainer".to_string(), rule.to_string())],
                "{source}"
            );
        }
    }

    #[test]
    fn a_document_rule_inside_a_container_fails_in_html() {
        for source in [
            "#box[\n#set document(title: [A])\n]",
            "#heading[\n#set document(title: [A])\n x]",
        ] {
            assert_eq!(
                compile_html(source).unwrap_err(),
                [("DocumentRuleInContainer".to_string(), RULE.to_string())],
                "{source}"
            );
        }
    }

    #[test]
    fn a_document_rule_outside_containers_keeps_the_title() {
        for (source, title) in [
            ("#set document(title: [A])\nx", Some("A")),
            ("#[\n#set document(title: [A])\n x]", Some("A")),
            ("#strong[\n#set document(title: [A])\n x]", Some("A")),
            ("#emph[\n#set document(title: [A])\n x]", Some("A")),
            ("#link(\"https://a.b\")[\n#set document(title: [A])\n x]", Some("A")),
            ("#underline[\n#set document(title: [A])\n x]", Some("A")),
            ("#text(red)[\n#set document(title: [A])\n x]", Some("A")),
            ("#hide[\n#set document(title: [A])\n x]", Some("A")),
            ("#align(center)[\n#set document(title: [A])\n x]", Some("A")),
            ("#show heading: set document(title: [A])\n= H", Some("A")),
            ("#show: doc => { set document(title: [A]); doc }\nx", Some("A")),
            ("#set document(title: [A])\n#box[\n#set text(red)\nx]\n#heading[y]", Some("A")),
            ("#set document(title: [A])\n#show heading: it => box(it)\n= H\n#footnote[f]", Some("A")),
            ("#box[\n#set document()\n]", None),
            ("#box[\n#set document(title: [A]) if false\n]", None),
        ] {
            assert_eq!(compile(source).unwrap(), title.map(str::to_string), "{source}");
        }
        assert_eq!(
            compile("#context { set document(title: [A]); [x] }").map(|_| ()),
            Ok(())
        );
        assert!(compile_html("#set document(title: [A])\n= H\nx").is_ok());
    }
}

mod raw_files_package {
    use super::*;
    use typst_core::entities::layout_types::Color;

    const SYNTAX: &str = "%YAML 1.2\n---\nname: Demo\nfile_extensions: [demo]\nscope: source.demo\ncontexts:\n  main:\n    - match: '\\bkw\\b'\n      scope: keyword.demo\n";
    const THEME: &str = concat!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n",
        "<plist version=\"1.0\"><dict>\n",
        "<key>name</key><string>T</string>\n",
        "<key>settings</key><array>\n",
        "<dict><key>settings</key><dict><key>foreground</key><string>#00FF00</string></dict></dict>\n",
        "<dict><key>scope</key><string>keyword</string><key>settings</key>",
        "<dict><key>foreground</key><string>#FF0000</string></dict></dict>\n",
        "</array></dict></plist>\n",
    );

    struct FilesWorld {
        base: crate::world::SystemWorld,
    }
    impl World for FilesWorld {
        fn library(&self) -> &typst_core::entities::world_types::Library {
            self.base.library()
        }
        fn book(&self) -> &typst_core::entities::font_book::FontBook {
            self.base.book()
        }
        fn main(&self) -> FileId {
            self.base.main()
        }
        fn source(&self, id: FileId) -> FileResult<Source> {
            self.base.source(id)
        }
        fn file(&self, id: FileId) -> FileResult<Bytes> {
            self.base.file(id)
        }
        fn font(&self, index: usize) -> Option<Font> {
            self.base.font(index)
        }
        fn today(
            &self,
            offset: Option<typst_core::entities::duration::Duration>,
        ) -> Option<Datetime> {
            self.base.today(offset)
        }
        fn resolve_path(
            &self,
            id: FileId,
            path: &str,
        ) -> Result<
            typst_core::entities::path::RootedPath,
            typst_core::entities::source_result::Message,
        > {
            self.base.resolve_path(id, path)
        }
        fn read_path(
            &self,
            path: &typst_core::entities::path::RootedPath,
        ) -> Result<Arc<Vec<u8>>, typst_core::entities::source_result::Message> {
            match path.vpath().get_with_slash() {
                "/demo.sublime-syntax" => Ok(Arc::new(SYNTAX.as_bytes().to_vec())),
                "/t.tmTheme" => Ok(Arc::new(THEME.as_bytes().to_vec())),
                "/latin1.sublime-syntax" => Ok(Arc::new(vec![b'a', 0xff])),
                _ => self.base.read_path(path),
            }
        }
    }

    type Compiled = (Result<PagedDocument, Vec<(String, String)>>, Vec<String>);

    fn compile(source: &str) -> Compiled {
        let world = FilesWorld {
            base: crate::world::SystemWorld::for_stdin(".", source.into()),
        };
        let main = world.source(world.main()).unwrap();
        let mut timings = Timings::default();
        let (result, warnings) =
            compile_to_paged_document_full_error(&world, &main, false, &mut timings);
        let result = result.map_err(|errors| {
            errors
                .iter()
                .map(|error| {
                    let at = main
                        .span_byte_range(error.span)
                        .and_then(|range| main.text().get(range))
                        .unwrap_or("detached")
                        .to_string();
                    let described = error.described();
                    let key = described.split('(').next().unwrap_or_default().to_string();
                    (key, at)
                })
                .collect()
        });
        (result, warnings.iter().map(|warning| warning.described()).collect())
    }

    fn text(source: &str) -> String {
        let (result, _) = compile(source);
        result.unwrap().plain_text().split_whitespace().collect()
    }

    fn fills(
        items: &[FrameItem],
        out: &mut Vec<(String, Option<typst_core::entities::paint::Paint>)>,
    ) {
        for item in items {
            match item {
                FrameItem::Text { text, style, .. }
                | FrameItem::TextShaped { text, style, .. } => {
                    out.push((text.to_string(), style.fill.clone()))
                }
                FrameItem::Group { items, .. }
                | FrameItem::Link { items, .. }
                | FrameItem::TextReplacement { items, .. }
                | FrameItem::Semantic { items, .. } => fills(items, out),
                FrameItem::TextSeparator { .. }
                | FrameItem::Line { .. }
                | FrameItem::Glyph { .. }
                | FrameItem::Image { .. }
                | FrameItem::Shape { .. } => {}
            }
        }
    }

    fn fill_of(source: &str, needle: &str) -> Option<typst_core::entities::paint::Paint> {
        let (result, _) = compile(source);
        let doc = result.unwrap();
        let mut out = Vec::new();
        fills(&doc.pages[0].items, &mut out);
        out.into_iter()
            .find(|(text, _)| text == needle)
            .unwrap_or_else(|| panic!("{needle} not laid out in {source}"))
            .1
    }

    #[test]
    fn syntax_and_theme_files_highlight() {
        let red = Some(Color::rgb(0xff, 0, 0).into());
        let green = Some(Color::rgb(0, 0xff, 0).into());
        for source in [
            "#set raw(syntaxes: \"/demo.sublime-syntax\", theme: \"/t.tmTheme\")\n```demo\nkw x\n```",
            "#raw(\"kw x\", lang: \"demo\", syntaxes: path(\"/demo.sublime-syntax\"), theme: path(\"/t.tmTheme\"))",
            "#set raw(theme: bytes(read(\"/t.tmTheme\")))\n#raw(\"kw x\", lang: \"demo\", syntaxes: (bytes(read(\"/demo.sublime-syntax\")),))",
        ] {
            assert_eq!(fill_of(source, "kw"), red, "{source}");
            assert_ne!(fill_of(source, "x"), green, "{source}");
        }
        assert_ne!(fill_of("```demo\nkw x\n```", "kw"), red);
        assert_ne!(
            fill_of("#set raw(theme: \"/t.tmTheme\")\n#set raw(theme: auto)\n#raw(\"kw x\", lang: \"demo\", syntaxes: \"/demo.sublime-syntax\")", "kw"),
            red
        );
    }

    #[test]
    fn syntax_and_theme_fields_keep_their_sources() {
        for (source, expected) in [
            ("#show raw: it => [#it.syntaxes.len() #repr(it.theme)]\n`a`", "0auto"),
            (
                "#set raw(syntaxes: \"/demo.sublime-syntax\")\n#set raw(syntaxes: path(\"/demo.sublime-syntax\"))\n#set raw(theme: \"/t.tmTheme\")\n#show raw: it => [#it.syntaxes.map(repr).join(\";\") #repr(it.theme)]\n`a`",
                "\"/demo.sublime-syntax\";path(\"/demo.sublime-syntax\")\"/t.tmTheme\"",
            ),
            (
                "#set raw(syntaxes: \"/demo.sublime-syntax\")\n#show raw: it => it.syntaxes.map(repr).join(\";\")\n#raw(\"a\", syntaxes: bytes(read(\"/demo.sublime-syntax\")))",
                "bytes(134)",
            ),
            (
                "#set raw(theme: \"/t.tmTheme\")\n#show raw: it => repr(it.theme)\n#raw(\"a\", theme: none)\n#raw(\"b\", theme: auto)\n`c`",
                "noneauto\"/t.tmTheme\"",
            ),
        ] {
            assert_eq!(text(source), expected, "{source}");
        }
        let (_, warnings) = compile("#set raw(syntaxes: \"/demo.sublime-syntax\")\nx");
        assert!(!warnings.iter().any(|w| w == "SetPropertyNoEffect"), "{warnings:?}");
    }

    #[test]
    fn missing_or_invalid_files_fail_at_the_argument() {
        let bad_regex = "#raw(\"text\", lang: \"a\", syntaxes: bytes(\"name: lang\\nfile_extensions: [a]\\nscope: source\\ncontexts:\\n  main:\\n    - match: '\\\\'\\n\"))";
        for (source, key, at) in [
            ("#set raw(syntaxes: \"/nope.sublime-syntax\")", "FileNotFound", "\"/nope.sublime-syntax\""),
            ("#set raw(theme: \"/nope.tmTheme\")", "FileNotFound", "\"/nope.tmTheme\""),
            ("#raw(\"a\", theme: \"/nope.tmTheme\")", "FileNotFound", "\"/nope.tmTheme\""),
            ("#raw(\"a\", syntaxes: \"/nope.sublime-syntax\")", "FileNotFound", "\"/nope.sublime-syntax\""),
            ("#set raw(syntaxes: bytes(\"x\"))", "FailedToParse", "bytes(\"x\")"),
            ("#set raw(theme: bytes(\"x\"))", "FailedToParse", "bytes(\"x\")"),
            (bad_regex, "FailedToParse", "bytes(\"name: lang\\nfile_extensions: [a]\\nscope: source\\ncontexts:\\n  main:\\n    - match: '\\\\'\\n\")"),
            ("#set raw(syntaxes: bytes((255,)))", "BytesNotValidUtf8At", "bytes((255,))"),
            ("#set raw(syntaxes: \"/latin1.sublime-syntax\")", "FileNotValidUtf8", "\"/latin1.sublime-syntax\""),
            ("#set raw(syntaxes: 1)", "ExpectedFound", "1"),
            ("#raw(\"a\", syntaxes: 1)", "ExpectedFound", "1"),
            ("#raw(\"a\", theme: 1)", "ExpectedFound", "1"),
            ("#set raw(syntaxes: (\"/demo.sublime-syntax\", 1))", "ExpectedFound", "(\"/demo.sublime-syntax\", 1)"),
        ] {
            let (result, _) = compile(source);
            assert_eq!(
                result.err(),
                Some(vec![(key.to_string(), at.to_string())]),
                "{source}"
            );
        }
    }
}

mod math_font_package {
    use super::*;
    use typst_core::entities::source_result::{MessageKey, Severity};

    struct Compiled {
        errors: Vec<(MessageKey, String)>,
        warnings: Vec<(MessageKey, String, Vec<MessageKey>)>,
        families: Vec<String>,
    }

    fn base_fonts(pdf: &[u8]) -> Vec<String> {
        let text = String::from_utf8_lossy(pdf);
        let mut out = Vec::new();
        for part in text.split("/BaseFont /").skip(1) {
            let name: String =
                part.chars().take_while(|c| !c.is_whitespace() && *c != '/').collect();
            let name = name.split_once('+').map_or(name.as_str(), |(_, n)| n);
            let name = name.trim_end_matches("-Identity-H").to_string();
            if !out.contains(&name) {
                out.push(name);
            }
        }
        out
    }

    fn compile(source: &str) -> Compiled {
        let world = crate::world::SystemWorld::for_stdin(".", source.into())
            .with_embedded_fonts();
        let main = world.source(world.main()).unwrap();
        let mut timings = Timings::default();
        let (result, warnings) =
            compile_to_paged_document_full_error(&world, &main, false, &mut timings);
        let at = |span| {
            main.span_byte_range(span)
                .and_then(|range| main.text().get(range))
                .unwrap_or("detached")
                .to_string()
        };
        let mut families = Vec::new();
        let errors = match result {
            Ok(_) => {
                let (pdf, _) =
                    compile_to_pdf_bytes_full_error_and_document_id_with_features_and_tagged_and_pretty_override(
                        &world,
                        &main,
                        false,
                        None,
                        StreamMode::Verbose,
                        Some(false),
                        typst_core::entities::compiler_features::Features::default(),
                        None,
                    );
                families = base_fonts(&pdf.unwrap());
                Vec::new()
            }
            Err(errors) => errors.iter().map(|e| (e.message.key, at(e.span))).collect(),
        };
        let warnings = warnings
            .iter()
            .filter(|w| w.severity == Severity::Warning)
            .map(|w| {
                (w.message.key, at(w.span), w.hints.iter().map(|hint| hint.key).collect())
            })
            .collect();
        Compiled { errors, warnings, families }
    }

    const MONO: &str = "DejaVuSansMono";
    const MATH: &str = "NewCMMath-Book";

    #[test]
    fn show_rules_of_the_equation_choose_its_font() {
        for source in [
            "#show math.equation: set text(font: \"DejaVu Sans Mono\")\n$1 + 2$",
            "#show math.equation: it => { set text(font: \"DejaVu Sans Mono\"); it }\n$1 + 2$",
        ] {
            let compiled = compile(source);
            assert!(compiled.errors.is_empty(), "{source}: {:?}", compiled.errors);
            assert_eq!(compiled.families, vec![MONO.to_string()], "{source}");
        }
        for source in [
            "#text(font: \"DejaVu Sans Mono\")[$1 + 2$]",
            "#set text(font: \"Nope\", fallback: false)\n$1 + 2$",
        ] {
            let compiled = compile(source);
            assert!(compiled.errors.is_empty(), "{source}: {:?}", compiled.errors);
            assert_eq!(compiled.families, vec![MATH.to_string()], "{source}");
        }
        let nested = compile(
            "#show math.equation.where(block: true): set text(font: \"DejaVu Sans Mono\")\n$ 1 + #box($2$) $",
        );
        assert_eq!(nested.families, vec![MONO.to_string(), MATH.to_string()]);
    }

    #[test]
    fn missing_families_without_fallback_fail_at_the_equation() {
        let rule = "#show math.equation: set text(font: \"Nope\", fallback: false)\n";
        for (body, at) in [("$ 1 $", "$ 1 $"), ("$ $", "$ $"), ("x $1$ y", "$1$")] {
            let compiled = compile(&format!("{rule}{body}"));
            assert_eq!(
                compiled.errors,
                vec![(MessageKey::NoFontFound, at.to_string())],
                "{body}"
            );
        }
        for source in [
            "#show math.equation: set text(font: \"Nope\")\n$1$",
            "#show math.equation: set text(font: (\"Nope\", \"New Computer Modern Math\"), fallback: false)\n$1$",
        ] {
            let compiled = compile(source);
            assert!(compiled.errors.is_empty(), "{source}: {:?}", compiled.errors);
            assert_eq!(compiled.families, vec![MATH.to_string()], "{source}");
        }
    }

    #[test]
    fn base_font_without_math_table_warns_once_with_hint() {
        let compiled = compile(
            "#show math.equation: set text(font: (\"Nope\", \"DejaVu Sans Mono\"))\n$1 + 2$",
        );
        let math: Vec<_> = compiled
            .warnings
            .iter()
            .filter(|(key, ..)| *key == MessageKey::FontNotDesignedForMath)
            .collect();
        assert_eq!(
            math,
            vec![&(
                MessageKey::FontNotDesignedForMath,
                "$1 + 2$".to_string(),
                vec![MessageKey::RenderingMayBePoor]
            )]
        );
        let quiet = compile("#show math.equation: set text(font: \"Nope\")\n$1$");
        assert!(quiet
            .warnings
            .iter()
            .all(|(key, ..)| *key != MessageKey::FontNotDesignedForMath));
    }

    #[test]
    fn no_fallback_keeps_other_fonts_out() {
        let compiled = compile(
            "#show math.equation: set text(font: \"DejaVu Sans Mono\", fallback: false)\n$a 1 ∑$",
        );
        assert!(compiled.errors.is_empty(), "{:?}", compiled.errors);
        assert_eq!(compiled.families, vec![MONO.to_string()]);
        let open =
            compile("#show math.equation: set text(font: \"DejaVu Sans Mono\")\n$a 1$");
        assert!(open.families.contains(&MATH.to_string()), "{:?}", open.families);
    }
}

#[cfg(test)]
mod layout_size_package {
    use super::*;

    fn errors(source: &str) -> Vec<String> {
        let world = mock_world(source);
        let mut timings = Timings::default();
        let (result, _) = compile_to_paged_document_full_error(
            &world,
            &world.source,
            false,
            &mut timings,
        );
        match result {
            Ok(_) => Vec::new(),
            Err(errors) => errors
                .iter()
                .map(|error| {
                    let at = world
                        .source
                        .span_byte_range(error.span)
                        .and_then(|range| source.get(range))
                        .unwrap_or("detached");
                    format!("{:?} at {at}", error.message.key)
                })
                .collect(),
        }
    }

    fn size_is(setup: &str, width: &str, height: &str) {
        let source = format!(
            "{setup}\n#layout(s => {{\n  assert({width});\n  assert({height});\n  [ok]\n}})"
        );
        assert_eq!(errors(&source), Vec::<String>::new(), "{source}");
    }

    const INF: &str = "float.inf * 1pt";

    #[test]
    fn layout_receives_the_page_region() {
        let near =
            |axis: &str, value: f64| format!("calc.abs(s.{axis}.pt() - {value}) < 0.001");
        size_is("", &near("width", 453.5433), &near("height", 700.1575));
        size_is(
            "#set page(paper: \"a5\")",
            &near("width", 319.6400),
            &near("height", 495.3881),
        );
        size_is(
            "#set page(paper: \"a5\", width: 300pt)",
            &near("width", 228.5714),
            &near("height", 523.8470),
        );
        size_is(
            "#set page(width: 300pt)\n#set page(paper: \"a5\")",
            &near("width", 319.6400),
            &near("height", 495.3881),
        );
        size_is(
            "#set page(margin: 1cm)\n#set page(margin: auto)",
            &near("width", 453.5433),
            &near("height", 700.1575),
        );
        size_is(
            "#set page(margin: (left: 1cm))",
            &near("width", 496.0630),
            &near("height", 700.1575),
        );
        size_is(
            "#set page(width: auto)",
            &format!("s.width == {INF}"),
            &near("height", 641.4398),
        );
        size_is(
            "#set page(width: auto, height: auto)",
            &format!("s.width == {INF}"),
            &format!("s.height == {INF}"),
        );
    }

    #[test]
    fn infinite_sizes_fail_as_vanilla_does() {
        for (source, expected) in [
            (
                "#set page(width: auto, height: auto)\n#layout(size => line(length: size.width))",
                "LineInfiniteLength at line(length: size.width)",
            ),
            (
                "#set page(height: auto)\n#stack(spacing: float.inf * 1pt)[A][B]",
                "StackSpacingIsInfinite at stack(spacing: float.inf * 1pt)[A][B]",
            ),
            (
                "#grid(columns: (float.inf * 1pt,))[a]",
                "CannotExpandIntoInfiniteWidth at a",
            ),
            (
                "#table(columns: (10pt, float.inf * 1pt))[a][b]",
                "CannotExpandIntoInfiniteWidth at b",
            ),
            (
                "#grid(gutter: float.inf * 1pt, columns: 2)[A][B]",
                "GridInfiniteWidth at grid(gutter: float.inf * 1pt, columns: 2)[A][B]",
            ),
            (
                "#grid(rows: (float.inf * 1pt,))[a]",
                "GridInfiniteHeight at grid(rows: (float.inf * 1pt,))[a]",
            ),
            (
                "#grid(columns: (10pt, float.inf * 1pt))[a]",
                "CannotExpandIntoInfiniteWidth at detached",
            ),
            (
                "#grid(columns: (10pt,), rows: (float.inf * 1pt,))",
                "GridInfiniteHeight at grid(columns: (10pt,), rows: (float.inf * 1pt,))",
            ),
            (
                "#grid(columns: 1, row-gutter: float.inf * 1pt)[a][b]",
                "GridInfiniteHeight at grid(columns: 1, row-gutter: float.inf * 1pt)[a][b]",
            ),
        ] {
            assert_eq!(errors(source), [expected], "{source}");
        }
    }

    #[test]
    fn infinite_sizes_in_finite_regions_are_accepted() {
        for source in [
            "#stack(spacing: float.inf * 1pt)[A][B]",
            "#set page(width: auto)\n#stack(spacing: float.inf * 1pt)[A][B]",
            "#stack(dir: ltr, spacing: float.inf * 1pt)[A][B]",
            "#box(stack(spacing: float.inf * 1pt)[A][B])",
            "#grid(columns: (10pt, float.inf * 1pt))",
            "#grid(columns: 1, row-gutter: float.inf * 1pt)[a]",
        ] {
            assert_eq!(errors(source), Vec::<String>::new(), "{source}");
        }
    }
}

mod grid_cells_package {
    use super::*;

    /// Each error as `Key [hint keys] at source text`, with the message arguments.
    fn errors(source: &str) -> Vec<String> {
        let world = mock_world(source);
        let mut timings = Timings::default();
        let (result, _) = compile_to_paged_document_full_error(
            &world,
            &world.source,
            false,
            &mut timings,
        );
        match result {
            Ok(_) => Vec::new(),
            Err(errors) => errors
                .iter()
                .map(|error| {
                    let at = world
                        .source
                        .span_byte_range(error.span)
                        .and_then(|range| source.get(range))
                        .unwrap_or("detached");
                    let hints: Vec<String> = error
                        .hints
                        .iter()
                        .map(|hint| format!("{:?}{:?}", hint.key, hint.args))
                        .collect();
                    format!(
                        "{:?}{:?} {hints:?} at {at}",
                        error.message.key, error.message.args
                    )
                })
                .collect(),
        }
    }

    fn fails(source: &str, expected: &str) {
        assert_eq!(errors(source), vec![expected.to_string()], "{source}");
    }

    #[test]
    fn table_children_in_a_grid_fail_with_their_hint() {
        let hint = |item: &str| format!("[\"UseCommandInstead[Text(\\\"{item}\\\")]\"]");
        for (child, key, item) in [
            ("table.cell[]", "TableCellAsGridCell", "grid.cell"),
            ("table.hline()", "TableHlineAsGridLine", "grid.hline"),
            ("table.vline()", "TableVlineAsGridLine", "grid.vline"),
            ("table.header[a]", "TableHeaderAsGridHeader", "grid.header"),
            ("table.footer[a]", "TableFooterAsGridFooter", "grid.footer"),
        ] {
            fails(
                &format!("#grid([x], {child})"),
                &format!("{key}[] {} at {child}", hint(item)),
            );
        }
    }

    #[test]
    fn grid_cells_fail_where_their_span_does_not_fit() {
        let exceeds = "CellColspanExceeds[] [\"TryPlacingCellElsewhere[]\"]";
        let spans = |x: i64, y: i64| {
            format!(
                "CellSpansPlacedCell[Int({x}), Int({y})] [\"TrySpecifyingOrderOrSpan[]\"]"
            )
        };
        fails(
            "#grid(columns: 3, [a], grid.cell(colspan: 3)[b])",
            &format!("{exceeds} at grid.cell(colspan: 3)[b]"),
        );
        fails(
            "#grid(columns: 3, [a], [b], grid.cell(colspan: 2)[c])",
            &format!("{exceeds} at grid.cell(colspan: 2)[c]"),
        );
        fails(
            "#grid(columns: 2, grid.header[h], [a], grid.cell(colspan: 3)[b])",
            &format!("{exceeds} at grid.cell(colspan: 3)[b]"),
        );
        fails(
            "#grid(columns: 3, grid.cell(colspan: 4)[b])",
            &format!("{exceeds} at grid.cell(colspan: 4)[b]"),
        );
        fails(
            "#grid(columns: 3, grid.cell(x: 2, y: 0)[x], [a], grid.cell(colspan: 2)[b])",
            &format!("{} at grid.cell(colspan: 2)[b]", spans(2, 0)),
        );
        fails(
            "#grid(columns: 2, [a], grid.cell(x: 1, y: 1)[x], grid.cell(rowspan: 2)[b])",
            &format!("{} at grid.cell(rowspan: 2)[b]", spans(1, 1)),
        );
        fails(
            "#grid(columns: 3, grid.cell(x: 2, y: 0)[x], grid.cell(x: 1, y: 0, colspan: 2)[b])",
            &format!("{} at grid.cell(x: 1, y: 0, colspan: 2)[b]", spans(2, 0)),
        );
    }

    #[test]
    fn grids_vanilla_accepts_still_compile() {
        for source in [
            "#grid(columns: 2, grid.cell(rowspan: 2)[a], [b], [c], [d])",
            "#grid(columns: 2, grid.cell(colspan: 2, rowspan: 2)[b], [c], [d])",
            "#grid(columns: 2, grid.cell(x: 1)[a], grid.cell(x: 1)[b], [c])",
            "#let c = grid.cell(x: 1, fill: red)[a]\n#grid(columns: 2, c, [b])",
            "#grid(columns: 2, grid.cell(x: 1, y: 0)[a], [b], [c])",
        ] {
            assert_eq!(errors(source), Vec::<String>::new(), "{source}");
        }
    }
}

mod calc_bounds_package {
    use super::*;

    /// Each error as `Key at source text`.
    fn errors(source: &str) -> Vec<String> {
        let world = mock_world(source);
        let mut timings = Timings::default();
        let (result, _) = compile_to_paged_document_full_error(
            &world,
            &world.source,
            false,
            &mut timings,
        );
        match result {
            Ok(_) => Vec::new(),
            Err(errors) => errors
                .iter()
                .map(|error| {
                    let at = world
                        .source
                        .span_byte_range(error.span)
                        .and_then(|range| source.get(range))
                        .unwrap_or("detached");
                    format!("{:?} at {at}", error.message.key)
                })
                .collect(),
        }
    }

    #[test]
    fn rounding_out_of_range_fails_at_the_call() {
        for call in [
            "calc.floor(-9223372036854775809.5)",
            "calc.floor(-9223372036854775808.0)",
            "calc.ceil(-9223372036854775809.5)",
            "calc.trunc(-9223372036854775809.5)",
            "calc.floor(9223372036854775808.0)",
            "calc.ceil(9.3e18)",
            "calc.floor(-calc.inf)",
            "calc.floor(decimal(\"-9223372036854775809.5\"))",
            "calc.trunc(decimal(\"9223372036854775808\"))",
            "calc.quo(-9223372036854775808.0, 1)",
            "calc.quo(1e300, 1.0)",
        ] {
            let source = format!("#{call}");
            assert_eq!(
                errors(&source),
                vec![format!("ResultTooLarge at {call}")],
                "{source}"
            );
        }
        let call = "calc.quo(decimal(\"1000\"), 1.5)";
        assert_eq!(
            errors(&format!("#{call}")),
            vec![format!("CannotApplyDecimalFloat at {call}")]
        );
        assert_eq!(
            errors("#calc.quo(5, 0)"),
            vec!["DivisorMustNotBeZero at 0".to_string()]
        );
    }

    #[test]
    fn values_inside_the_bounds_still_convert() {
        let source =
            "#assert.eq(calc.floor(-9223372036854774784.0), -9223372036854774784)\n\
            #assert.eq(calc.ceil(9223372036854774784.0), 9223372036854774784)\n\
            #assert.eq(calc.trunc(int.min), int.min)\n\
            #assert.eq(calc.quo(int.min, 1), int.min)\n\
            #assert.eq(calc.quo(-9.2e18, 1.0), -9200000000000000000)\n\
            #assert.eq(calc.floor(decimal(\"-9223372036854775808\")), int.min)";
        assert_eq!(errors(source), Vec::<String>::new());
    }
}

mod highlight_package {
    use super::*;
    use typst_core::entities::{
        frame_paint::FramePaint,
        geometry::ShapeKind,
        layout_types::{Color, FrameItem},
    };

    fn rgb(c: &Color) -> [u8; 3] {
        let (r, g, b, _) = c.to_rgba_f32();
        [r, g, b].map(|v| (v * 255.0).round() as u8)
    }

    fn collect(items: &[FrameItem], out: &mut Vec<FrameItem>) {
        for item in items {
            match item {
                FrameItem::Shape { .. } | FrameItem::Text { .. } => {
                    out.push(item.clone())
                }
                FrameItem::Group { items, .. }
                | FrameItem::Link { items, .. }
                | FrameItem::Semantic { items, .. }
                | FrameItem::TextReplacement { items, .. } => collect(items, out),
                FrameItem::TextShaped { .. }
                | FrameItem::Glyph { .. }
                | FrameItem::TextSeparator { .. }
                | FrameItem::Image { .. }
                | FrameItem::Line { .. } => {}
            }
        }
    }

    /// Shapes and texts of every page, in paint order.
    fn items(body: &str) -> Vec<FrameItem> {
        let source =
            format!("#set page(width: 200pt, height: auto, margin: 10pt)\n{body}");
        let world = mock_world(&source);
        let mut timings = Timings::default();
        let (result, _) = compile_to_paged_document_full_error(
            &world,
            &world.source,
            false,
            &mut timings,
        );
        let doc = result.expect("valid highlight source");
        let mut out = Vec::new();
        for page in &doc.pages {
            collect(&page.items, &mut out);
        }
        out
    }

    /// Filled rectangles as `(x, width)`, with the fill colour.
    fn filled(items: &[FrameItem]) -> Vec<(f64, f64, [u8; 3])> {
        items
            .iter()
            .filter_map(|item| match item {
                FrameItem::Shape {
                    pos,
                    kind: ShapeKind::Rect | ShapeKind::RoundedRect { .. },
                    width,
                    fill: Some(FramePaint::Solid(color)),
                    ..
                } => Some((pos.x.0, *width, rgb(color))),
                _ => None,
            })
            .collect()
    }

    fn texts(items: &[FrameItem]) -> Vec<f64> {
        items
            .iter()
            .filter_map(|item| match item {
                FrameItem::Text { pos, .. } => Some(pos.x.0),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn one_rectangle_covers_a_run_and_its_spaces() {
        let all = items("#highlight(fill: blue)[abc def ghi]");
        let rects = filled(&all);
        assert_eq!(rects.len(), 1, "{rects:?}");
        let (x, width, color) = rects[0];
        assert_eq!(color, rgb(&Color::rgb(0, 116, 217)));
        let words = texts(&all);
        assert_eq!(words.len(), 3, "{words:?}");
        assert!(x <= words[0] + 1e-6 && x + width > words[2], "{rects:?} {words:?}");
    }

    #[test]
    fn a_style_change_starts_another_rectangle() {
        let all = items("#highlight(fill: blue)[abc *def* ghi]");
        let rects = filled(&all);
        assert_eq!(rects.len(), 3, "{rects:?}");
        for pair in rects.windows(2) {
            assert!((pair[0].0 + pair[0].1 - pair[1].0).abs() < 1e-6, "{rects:?}");
        }
    }

    #[test]
    fn each_line_has_its_own_rectangle() {
        let all = items("#highlight(fill: blue)[#lorem(30)]");
        let rects = filled(&all);
        assert!(rects.len() >= 2, "{rects:?}");
        let mut lines: Vec<i64> = all
            .iter()
            .filter_map(|item| match item {
                FrameItem::Text { pos, .. } => Some((pos.y.0 * 1000.0).round() as i64),
                _ => None,
            })
            .collect();
        lines.dedup();
        assert_eq!(rects.len(), lines.len(), "{rects:?}");
    }

    #[test]
    fn stroke_draws_around_the_run() {
        let all = items("#highlight(stroke: 2pt + blue)[abc def]");
        let stroked: Vec<_> = all
            .iter()
            .filter_map(|item| match item {
                FrameItem::Shape { stroke: Some(stroke), width, .. } => {
                    Some((stroke.thickness, *width))
                }
                _ => None,
            })
            .collect();
        assert_eq!(stroked.len(), 1, "{stroked:?}");
        assert!((stroked[0].0 - 2.0).abs() < 1e-9, "{stroked:?}");
        assert_eq!(filled(&all).len(), 1);
    }

    #[test]
    fn side_strokes_paint_each_side() {
        let all = items(
            "#highlight(stroke: (top: blue, left: red, bottom: green, right: orange))[abc]",
        );
        let mut paints: Vec<[u8; 3]> = all
            .iter()
            .filter_map(|item| match item {
                FrameItem::Shape {
                    kind: ShapeKind::Path(_),
                    fill: Some(FramePaint::Solid(color)),
                    ..
                } => Some(rgb(color)),
                _ => None,
            })
            .collect();
        paints.sort();
        let mut wanted = [
            rgb(&Color::rgb(0, 116, 217)),
            rgb(&Color::rgb(255, 65, 54)),
            rgb(&Color::rgb(46, 204, 64)),
            rgb(&Color::rgb(255, 133, 27)),
        ];
        wanted.sort();
        assert_eq!(paints, wanted.to_vec());
    }

    #[test]
    fn a_highlight_in_a_sub_frame_covers_its_spaces() {
        let all = items("#align(center, highlight(fill: blue)[abc def])");
        assert_eq!(filled(&all).len(), 1, "{:?}", filled(&all));
    }

    #[test]
    fn highlighted_figures_keep_their_aligned_lines() {
        let all = items(
            "#show par: highlight\n#figure[Text]\n#figure([Text], caption: [A caption])",
        );
        let rects = filled(&all);
        assert!(rects.len() >= 2, "{rects:?}");
        assert!((rects[0].1 - rects[1].1).abs() < 1e-6, "{rects:?}");
    }

    #[test]
    fn a_stroke_of_the_wrong_type_names_the_stroke_casts() {
        let world = mock_world("#highlight(stroke: 5)[x]");
        let mut timings = Timings::default();
        let (result, _) = compile_to_paged_document_full_error(
            &world,
            &world.source,
            false,
            &mut timings,
        );
        let Err(errors) = result else { panic!("an integer is not a stroke") };
        let message = format!("{:?}", errors[0].message);
        assert!(message.contains("dictionary") && !message.contains("auto"), "{message}");
    }

    #[test]
    fn stroke_and_radius_round_the_border() {
        let all = items("#highlight(stroke: 1pt, radius: 3pt)[abc def]");
        let rounded = all.iter().any(|item| {
            matches!(
                item,
                FrameItem::Shape {
                    kind: ShapeKind::RoundedRect { .. },
                    stroke: Some(_),
                    ..
                }
            )
        });
        assert!(rounded, "{all:?}");
    }
}

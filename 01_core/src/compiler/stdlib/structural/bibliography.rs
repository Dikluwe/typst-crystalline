//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/structural/bibliography.md
//! @prompt-hash 166e1c54
//! @layer L1
//! @updated 2026-08-12
//!
//! Nativas de bibliografia: `bibliography`, `cite`, e os extractores de
//! entradas e de forma/estilo de citação.
//!
//! Extraído de `stdlib/structural.rs` no Passo 1014 conforme ADR-0109
//! (atomização — forma B, free function no arquivo da unidade).

use std::sync::Arc;

use crate::entities::file_id::FileId;

use crate::compiler::eval::EvalContext;
use crate::compiler::stdlib::layout::positional_value_span;
use crate::compiler::stdlib::{
    expected_diag, expected_label_diags, found_diag, key_diag, missing_arg_diag,
    unexpected_named_diag,
};
use crate::entities::args::Args;
use crate::entities::content::Content;
use crate::entities::source_result::{MessageArg, MessageKey, SourceResult};
use crate::entities::span::Span;
use crate::entities::style::Styles;
use crate::entities::value::Value;

/// The styles the language accepts for `cite(style:)`, as its message lists them.
const CITE_STYLES: [&str; 97] = [
    "path",
    "string",
    "bytes",
    "\"alphanumeric\"",
    "\"american-anthropological-association\"",
    "\"american-chemical-society\"",
    "\"american-geophysical-union\"",
    "\"american-institute-of-aeronautics-and-astronautics\"",
    "\"american-institute-of-physics\"",
    "\"american-medical-association\"",
    "\"american-meteorological-society\"",
    "\"american-physics-society\"",
    "\"american-physiological-society\"",
    "\"american-political-science-association\"",
    "\"american-psychological-association\"",
    "\"apa\"",
    "\"american-society-for-microbiology\"",
    "\"american-society-of-civil-engineers\"",
    "\"american-society-of-mechanical-engineers\"",
    "\"american-sociological-association\"",
    "\"angewandte-chemie\"",
    "\"annual-reviews\"",
    "\"annual-reviews-author-date\"",
    "\"associacao-brasileira-de-normas-tecnicas\"",
    "\"association-for-computing-machinery\"",
    "\"biomed-central\"",
    "\"bristol-university-press\"",
    "\"british-medical-journal\"",
    "\"bmj\"",
    "\"cell\"",
    "\"chicago-author-date\"",
    "\"chicago-notes\"",
    "\"chicago-fullnotes\"",
    "\"chicago-shortened-notes\"",
    "\"copernicus\"",
    "\"cse-citation-sequence-brackets-8th-edition\"",
    "\"council-of-science-editors\"",
    "\"cse-name-year\"",
    "\"council-of-science-editors-author-date\"",
    "\"current-opinion\"",
    "\"deutsche-gesellschaft-für-psychologie\"",
    "\"deutsche-sprache\"",
    "\"elsevier-harvard\"",
    "\"elsevier-vancouver\"",
    "\"elsevier-with-titles\"",
    "\"frontiers\"",
    "\"future-medicine\"",
    "\"future-science\"",
    "\"gb-7714-2005-numeric\"",
    "\"gb-7714-2015-author-date\"",
    "\"gb-7714-2015-note\"",
    "\"gb-7714-2015-numeric\"",
    "\"gost-r-705-2008-numeric\"",
    "\"harvard-cite-them-right\"",
    "\"institute-of-electrical-and-electronics-engineers\"",
    "\"ieee\"",
    "\"institute-of-physics-numeric\"",
    "\"iso-690-author-date\"",
    "\"iso-690-numeric\"",
    "\"karger\"",
    "\"mary-ann-liebert-vancouver\"",
    "\"modern-humanities-research-association-notes\"",
    "\"modern-humanities-research-association\"",
    "\"modern-language-association\"",
    "\"mla\"",
    "\"modern-language-association-8\"",
    "\"mla-8\"",
    "\"multidisciplinary-digital-publishing-institute\"",
    "\"nature\"",
    "\"nlm-citation-sequence\"",
    "\"vancouver\"",
    "\"nlm-citation-sequence-superscript\"",
    "\"vancouver-superscript\"",
    "\"pensoft\"",
    "\"public-library-of-science\"",
    "\"plos\"",
    "\"royal-society-of-chemistry\"",
    "\"sage-vancouver\"",
    "\"sist02\"",
    "\"spie\"",
    "\"springer-basic\"",
    "\"springer-basic-author-date\"",
    "\"springer-fachzeitschriften-medizin-psychologie\"",
    "\"springer-humanities-author-date\"",
    "\"springer-lecture-notes-in-computer-science\"",
    "\"springer-mathphys\"",
    "\"springer-socpsych-author-date\"",
    "\"springer-vancouver\"",
    "\"taylor-and-francis-chicago-author-date\"",
    "\"taylor-and-francis-national-library-of-medicine\"",
    "\"the-institution-of-engineering-and-technology\"",
    "\"the-lancet\"",
    "\"thieme\"",
    "\"trends\"",
    "\"turabian-author-date\"",
    "\"turabian-fullnote-8\"",
    "auto",
];

/// The `form` values the language accepts for `cite`, as its message lists them.
const CITE_FORMS: [&str; 6] =
    ["\"normal\"", "\"prose\"", "\"full\"", "\"author\"", "\"year\"", "none"];

// ── Sentinelas e construtores de nós estruturais (Passo 69) ─────────────────

/// Coage `Value::Array<Value::Dict>` para `Vec<BibEntry>` per
/// diagnóstico P159A §5 + P159D §5.1 + P159E §5.1 + P159G §5.1.
/// Cada Dict valida 4 fields obrigatórios (`key`/`author`/
/// `title`/`year`) + 4 opcionais comuns (`volume`/`pages`/
/// `journal`/`publisher` — Passo 159D) + 2 opcionais identificadores
/// digitais (`url`/`doi` — Passo 159E) + 6 opcionais restantes
/// comuns (`editor`/`series`/`note`/`isbn`/`location`/
/// `organization` — Passo 159G).
///
/// Helper privado P159A extendido em P159D + P159E + P159G; sem
/// promoção (N=1; política consistente N=2-3 mínima — `optional_str`
/// inline helper **N=12 cumulativos** largamente acima limiar).
///
/// **Validações hard**:
/// - Argumento posicional deve ser `Value::Array`.
/// - Cada elemento Array deve ser `Value::Dict`.
/// - Dict deve ter 4 keys obrigatórias.
/// - `key`/`author`/`title` devem ser `Value::Str`.
/// - `year` deve ser `Value::Int` >= 0.
/// - 12 opcionais (volume/pages/journal/publisher/url/doi/
///   editor/series/note/isbn/location/organization) — se
///   presentes, devem ser `Value::Str`; ausência aceite.
fn extract_bib_entries(
    val: Option<&Value>,
) -> SourceResult<Vec<crate::entities::bib_entry::BibEntry>> {
    use crate::entities::bib_entry::BibEntry;
    let arr = match val {
        Some(Value::Array(a)) => a,
        Some(other) => {
            return Err(vec![found_diag(
                Span::detached(),
                &["path", "string", "bytes", "array"],
                other,
            )])
        }
        None => return Ok(Vec::new()), // entries vazio aceitável
    };

    let mut entries = Vec::with_capacity(arr.len());
    for val in arr.iter() {
        let dict = match val {
            Value::Dict(d) => d,
            other => {
                return Err(vec![found_diag(Span::detached(), &["dictionary"], other)])
            }
        };

        let key = match dict.get("key") {
            Some(Value::Str(s)) => s.to_string(),
            Some(other) => {
                return Err(vec![found_diag(Span::detached(), &["string"], other)])
            }
            None => return Err(vec![missing_arg_diag(Span::detached(), "key")]),
        };

        let author = match dict.get("author") {
            Some(Value::Str(s)) => s.to_string(),
            Some(other) => {
                return Err(vec![found_diag(Span::detached(), &["string"], other)])
            }
            None => return Err(vec![missing_arg_diag(Span::detached(), "author")]),
        };

        let title = match dict.get("title") {
            Some(Value::Str(s)) => s.to_string(),
            Some(other) => {
                return Err(vec![found_diag(Span::detached(), &["string"], other)])
            }
            None => return Err(vec![missing_arg_diag(Span::detached(), "title")]),
        };

        let year = match dict.get("year") {
            Some(Value::Int(n)) if *n >= 0 => *n as u32,
            Some(Value::Int(_)) => {
                return Err(vec![key_diag(
                    Span::detached(),
                    MessageKey::NumberMustBeAtLeastZero,
                    vec![],
                )])
            }
            Some(other) => {
                return Err(vec![found_diag(Span::detached(), &["integer"], other)])
            }
            None => return Err(vec![missing_arg_diag(Span::detached(), "year")]),
        };

        // Passo 159D — fields opcionais. Helper inline para
        // parsing uniforme de field opcional Str.
        let optional_str = |field: &str| -> SourceResult<Option<String>> {
            match dict.get(field) {
                Some(Value::Str(s)) => Ok(Some(s.to_string())),
                Some(other) => {
                    Err(vec![found_diag(Span::detached(), &["string"], other)])
                }
                None => Ok(None),
            }
        };
        let volume = optional_str("volume")?;
        let pages = optional_str("pages")?;
        let journal = optional_str("journal")?;
        let publisher = optional_str("publisher")?;
        // Passo 159E — par natural url/doi (reuso optional_str
        // inline helper; cumulativo N=2 P159D + N=2 P159E = N=4).
        let url = optional_str("url")?;
        let doi = optional_str("doi")?;
        // Passo 159G — 6 fields restantes comuns hayagriva
        // (cumulativo N=4 + N=2 + N=6 = N=12 usos do helper).
        let editor = optional_str("editor")?;
        let series = optional_str("series")?;
        let note = optional_str("note")?;
        let isbn = optional_str("isbn")?;
        let location = optional_str("location")?;
        let organization = optional_str("organization")?;

        let mut entry = BibEntry::new(key, author, title, year);
        entry.volume = volume;
        entry.pages = pages;
        entry.journal = journal;
        entry.publisher = publisher;
        entry.url = url;
        entry.doi = doi;
        entry.editor = editor;
        entry.series = series;
        entry.note = note;
        entry.isbn = isbn;
        entry.location = location;
        entry.organization = organization;
        entries.push(entry);
    }
    Ok(entries)
}

/// `bibliography(entries: array, title: ?, style: ?, locale: ?)` → `Content::Bibliography`.
///
/// **Primeiro sub-passo Bibliography + Cite Model Fase 2** (par
/// acoplado com `cite`). Subset minimal per ADR-0054 graded
/// e diagnóstico P159A §1.
///
/// **Naming `bibliography` flat** (sem namespacing — paridade
/// padrão P157B).
///
/// **Atributos**:
/// - `entries`: `Array<Dict>` posicional ou named; cada Dict
///   tem keys obrigatórias `key`/`author`/`title`/`year`.
/// - `title: Content`/`Str` (named); ADR-0064 Caso A
///   (`Smart<Option<Content>>` vanilla → `Option<Box<Content>>`
///   cristalino); None ↔ ausente.
/// - `style: Str` (named); nome CSL built-in (ex: `"ieee"`, `"apa"`).
/// - `locale: Str` (named); locale override (ex: `"en-US"`, `"pt-PT"`).
///
/// **Atributos vanilla scope-out** per ADR-0054 graded:
/// `sources` (parsing externo), `lang`, `region`.
/// Refinos futuros NÃO reservados per política P158.
///
/// **P418** — input cristalino continua literal; quando `style` é
/// fornecido, o layout pode usar hayagriva/citationberg para CSL.
///
/// **P419** — input via path (`#bibliography("refs.bib")`) carrega
/// `.bib`/`.yaml`/`.json` de disco via `World::read_bytes` + hayagriva.
///
/// **P429 (DEBT-63)** — o style resolvido não fica no `BibliographyElem`;
/// é registado no `EvalContext` e transportado pelo `Module` até ao
/// `BibStore` do `TagIntrospector` no pipeline.
pub fn native_bibliography(
    ctx: &mut EvalContext,
    args: &Args,
    world: &dyn crate::contracts::world::World,
    current_file: FileId,
) -> SourceResult<Value> {
    // Validar named args.
    for key in args.named.keys() {
        if !["entries", "title", "style", "locale", "full"].contains(&key.as_str()) {
            return Err(vec![unexpected_named_diag(Span::detached(), key)]);
        }
    }
    let full = match args.named.get("full") {
        None => None,
        Some(Value::Bool(full)) => Some(*full),
        Some(other) => {
            return Err(vec![found_diag(Span::detached(), &["boolean"], other)])
        }
    };

    // P419: primeiro arg posicional pode ser path (Str) ou entries (Array/Dict).
    let (entries, path) = if let Some(named) = args.named.get("entries") {
        (extract_bib_entries(Some(named))?, None)
    } else if let Some(first) = args.items.first() {
        match first {
            value @ (Value::Str(_) | Value::Path(_)) => {
                let (rooted, bytes) =
                    crate::compiler::stdlib::read_path_value(value, world, current_file)?;
                let path = rooted.vpath().get_with_slash();
                let content = std::str::from_utf8(&bytes).map_err(|error| {
                    crate::compiler::stdlib::loading::not_valid_utf8_diags(
                        &bytes,
                        error.valid_up_to(),
                        path,
                    )
                })?;
                let loaded = crate::compiler::eval::bibliography::parse_bibliography(
                    content, path,
                )?;
                (loaded, Some(path.into()))
            }
            Value::Bytes(bytes) => {
                let content = std::str::from_utf8(bytes.as_slice()).map_err(|error| {
                    crate::compiler::stdlib::loading::not_valid_utf8_diags(
                        bytes.as_slice(),
                        error.valid_up_to(),
                        "bytes",
                    )
                })?;
                (
                    crate::compiler::eval::bibliography::parse_bibliography_data(
                        content,
                    )?,
                    None,
                )
            }
            Value::None
            | Value::Bool(..)
            | Value::Int(..)
            | Value::Float(..)
            | Value::Array(..)
            | Value::Dict(..)
            | Value::Module(..)
            | Value::Datetime(..)
            | Value::Func(..)
            | Value::Content(..)
            | Value::LocatedContent(..)
            | Value::Auto
            | Value::Length(..)
            | Value::Relative(..)
            | Value::Ratio(..)
            | Value::Angle(..)
            | Value::Color(..)
            | Value::Stroke(..)
            | Value::Fraction(..)
            | Value::Align(..)
            | Value::Location(..)
            | Value::Gradient(..)
            | Value::Regex(..)
            | Value::Tiling(..)
            | Value::Decimal(..)
            | Value::Duration(..)
            | Value::Version(..)
            | Value::Selector(..)
            | Value::Symbol(..)
            | Value::Args(..)
            | Value::State(..)
            | Value::Counter(..)
            | Value::Label(..)
            | Value::Dir(..)
            | Value::Type(..)
            | Value::SpotColorant(..) => (extract_bib_entries(Some(first))?, None),
        }
    } else {
        (Vec::new(), None)
    };

    // title: named opcional. P479 — default heading "Bibliography" quando não especificado.
    // Sem arg → heading L1 "Bibliography" (paridade vanilla; walk recursivo em e.title conta-o).
    // title: none → None (sem título). title: content/str → conteúdo do arg (sem wrapper).
    let title = match args.named.get("title") {
        Some(Value::Content(c)) => Some(c.clone()),
        Some(Value::Str(s)) => Some(Content::text(s.as_str())),
        Some(Value::None) => None,
        Some(other) => Some(Content::text(other.type_name())),
        None => Some(Content::styled(
            Content::heading(1, Content::text("Bibliography")),
            Styles::new().push_custom("heading.numbering", Value::Bool(false)),
        )),
    };

    // **P1034** — default do Typst vanilla para `bibliography.style` é "ieee".
    // `style: none` desactiva explicitamente (None); ausente usa default.
    let style_data = match args.named.get("style") {
        Some(Value::Bytes(bytes)) => {
            let content = std::str::from_utf8(bytes.as_slice()).map_err(|error| {
                crate::compiler::stdlib::loading::not_valid_utf8_diags(
                    bytes.as_slice(),
                    error.valid_up_to(),
                    "bytes",
                )
            })?;
            Some(crate::compiler::eval::bibliography::parse_style_data(content)?)
        }
        Some(_) | None => None,
    };
    let style = match args.named.get("style") {
        Some(Value::Bytes(bytes)) => {
            use std::hash::{Hash, Hasher};
            let mut hasher = std::collections::hash_map::DefaultHasher::new();
            bytes.as_slice().hash(&mut hasher);
            Some(format!("bytes:{:016x}", hasher.finish()).into())
        }
        Some(Value::Str(s)) => Some(s.clone()),
        Some(Value::None) => None,
        Some(_) => None,
        None => Some("ieee".into()),
    };

    let locale = args.named.get("locale").and_then(|v| match v {
        Value::Str(s) => Some(s.clone()),
        Value::None => None,
        Value::Bool(..)
        | Value::Int(..)
        | Value::Float(..)
        | Value::Array(..)
        | Value::Dict(..)
        | Value::Module(..)
        | Value::Datetime(..)
        | Value::Func(..)
        | Value::Content(..)
        | Value::LocatedContent(..)
        | Value::Auto
        | Value::Length(..)
        | Value::Relative(..)
        | Value::Ratio(..)
        | Value::Angle(..)
        | Value::Color(..)
        | Value::Stroke(..)
        | Value::Fraction(..)
        | Value::Align(..)
        | Value::Location(..)
        | Value::Gradient(..)
        | Value::Regex(..)
        | Value::Tiling(..)
        | Value::Bytes(..)
        | Value::Decimal(..)
        | Value::Duration(..)
        | Value::Version(..)
        | Value::Selector(..)
        | Value::Symbol(..)
        | Value::Args(..)
        | Value::State(..)
        | Value::Counter(..)
        | Value::Label(..)
        | Value::Dir(..)
        | Value::Path(..)
        | Value::Type(..)
        | Value::SpotColorant(..) => None,
    });

    // P420/P429 — resolve style (built-in ou custom .csl) em eval time e
    // regista-o no EvalContext para transporte via Module → BibStore.
    let elem = crate::entities::elements::bibliography::BibliographyElem {
        entries,
        path,
        title,
        full,
        style,
        locale,
    };
    if let Some(resolved) = style_data {
        ctx.register_bibliography_style(&elem, Arc::new(resolved));
    } else if let Some(s) = &elem.style {
        let resolved = Arc::new(crate::compiler::eval::bibliography::resolve_style(
            world,
            current_file,
            s.as_str(),
        )?);
        ctx.register_bibliography_style(&elem, resolved);
    }

    Ok(Value::Content(Content::Bibliography(Arc::new(elem))))
}

/// `cite(key, supplement: ?, form: ?, style: ?)` → `Content::Cite`.
///
/// Par com `bibliography` (acoplamento semântico vanilla
/// inseparável — cite referencia entries de bibliography).
///
/// **Naming `cite` flat** (paridade P157B).
///
/// **Atributos**:
/// - `key`: `Str` posicional obrigatório (referência a entry).
/// - `supplement: Content`/`Str` (named); ADR-0064 Caso A;
///   None ↔ ausente.
/// - `form: Str` (named); ADR-0064 Caso A (Passo 159C);
///   `"normal"`/`"prose"`/`"author"`/`"year"` ou `auto`/`none`/
///   ausente ↔ None (resolvido a Normal default em layout).
/// - `style: Str` (named); P468;
///   `"numeric"`/`"author-date"`/`"alphabetic"` ou `auto`/`none`/
///   ausente ↔ None (resolvido a Numeric default em layout fallback).
///
/// **Sem validação cross-reference** `key ∈ Bibliography.keys`
/// — diferida per ADR-0017 Introspection runtime adiada.
/// `cite("inexistente")` produz placeholder `[inexistente]`
/// sem erro; forms `Prose`/`Author`/`Year` caem no fallback
/// `[key]` se key não encontrada.
pub fn native_cite(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    // key posicional obrigatório.
    let key = match args.items.first() {
        Some(Value::Label(label)) => label.0.clone(),
        Some(other) => {
            return Err(expected_label_diags(positional_value_span(args, 0), other))
        }
        None => return Err(vec![missing_arg_diag(Span::detached(), "key")]),
    };

    // Validar named args.
    for k in args.named.keys() {
        if !["supplement", "form", "style"].contains(&k.as_str()) {
            return Err(vec![unexpected_named_diag(Span::detached(), k)]);
        }
    }

    let supplement = args.named.get("supplement").and_then(|v| match v {
        Value::Content(c) => Some(c.clone()),
        Value::Str(s) => Some(Content::text(s.as_str())),
        Value::None => None,
        other => Some(Content::text(other.type_name())),
    });

    let form = extract_citation_form(args.named.get("form"))?;
    let style = extract_citation_style(args.named.get("style"))?;

    Ok(Value::Content(Content::cite_with_style(key, supplement, form, style)))
}

/// Helper privado P159C — parsing `Value::Str` para
/// `Option<CitationForm>`. Strict matching (case-sensitive);
/// `auto`/`none`/ausente → None (resolvido a Normal default em
/// layout). String inválida rejeitada com mensagem listando forms
/// válidas.
fn extract_citation_form(
    val: Option<&Value>,
) -> SourceResult<Option<crate::entities::citation_form::CitationForm>> {
    use crate::entities::citation_form::CitationForm;
    match val {
        None | Some(Value::Auto) | Some(Value::None) => Ok(None),
        Some(Value::Str(s)) => match s.as_str() {
            "normal" => Ok(Some(CitationForm::Normal)),
            "prose" => Ok(Some(CitationForm::Prose)),
            "author" => Ok(Some(CitationForm::Author)),
            "year" => Ok(Some(CitationForm::Year)),
            _ => Err(vec![expected_diag(Span::detached(), &CITE_FORMS)]),
        },
        Some(other) => Err(vec![found_diag(Span::detached(), &CITE_FORMS, other)]),
    }
}

/// Helper privado P468 — parsing `Value::Str` para
/// `Option<CitationStyle>`. Strict matching (case-sensitive);
/// `auto`/`none`/ausente → None (resolvido a Numeric default em
/// layout fallback). String inválida rejeitada com mensagem listando
/// styles válidos.
fn extract_citation_style(
    val: Option<&Value>,
) -> SourceResult<Option<crate::entities::citation_style::CitationStyle>> {
    use crate::entities::citation_style::CitationStyle;
    match val {
        None | Some(Value::Auto) | Some(Value::None) => Ok(None),
        Some(Value::Str(s)) => match s.as_str() {
            "numeric" => Ok(Some(CitationStyle::Numeric)),
            "author-date" => Ok(Some(CitationStyle::AuthorDate)),
            "alphabetic" => Ok(Some(CitationStyle::Alphabetic)),
            other => Err(vec![key_diag(
                Span::detached(),
                MessageKey::UnknownStyle,
                vec![MessageArg::Text(other.to_string())],
            )]),
        },
        Some(other) => Err(vec![found_diag(Span::detached(), &CITE_STYLES, other)]),
    }
}

// ── Passo 295 — `footnote()` cluster Fase 1 (marker only) ─────────────────
//
// **Fase 1 P295 (HE marker only)**: variant minimal `Content::Footnote
// { body }`. Layouter emite apenas marker `[N]` superscript inline;
// body armazenado mas não renderizado no rodapé (sub-passo P295.1).
//
// Simplifications per ADR-0054 graded vs vanilla:
// - `numbering` field scope-out (cosmético; arabic default).
// - `FootnoteBody::Reference(Label)` scope-out (multi-ref futura).
//
// Padrão "variant rico" N=4 cumulativo **inalterado** — A.2 → (a)
// minimal.

#[cfg(test)]
mod batch_f_tests {
    use super::*;

    #[derive(Default)]
    struct TestWorld {
        library: crate::entities::world_types::Library,
        book: crate::entities::font_book::FontBook,
    }
    impl crate::contracts::world::World for TestWorld {
        fn library(&self) -> &crate::entities::world_types::Library {
            &self.library
        }
        fn book(&self) -> &crate::entities::font_book::FontBook {
            &self.book
        }
        fn main(&self) -> crate::entities::file_id::FileId {
            test_file()
        }
        fn source(
            &self,
            _: crate::entities::file_id::FileId,
        ) -> crate::entities::world_types::FileResult<crate::entities::source::Source>
        {
            Err(crate::entities::world_types::FileError::NotFound(Default::default()))
        }
        fn file(
            &self,
            _: crate::entities::file_id::FileId,
        ) -> crate::entities::world_types::FileResult<crate::entities::world_types::Bytes>
        {
            Err(crate::entities::world_types::FileError::NotFound(Default::default()))
        }
        fn font(&self, _: usize) -> Option<crate::entities::world_types::Font> {
            None
        }
        fn today(
            &self,
            _: Option<crate::entities::duration::Duration>,
        ) -> Option<crate::entities::world_types::Datetime> {
            None
        }
    }
    fn test_file() -> crate::entities::file_id::FileId {
        crate::entities::file_id::FileId::from_raw(std::num::NonZeroU16::new(1).unwrap())
    }

    #[test]
    fn batch_f_bibliography_locale_extension_preserves_projection() {
        for (locale, expected) in [
            (None, None),
            (Some(Value::None), None),
            (Some(Value::Str("en".into())), Some("en")),
            (Some(Value::Str("bad_locale".into())), Some("bad_locale")),
            (Some(Value::Bool(true)), None),
            (Some(Value::Int(3)), None),
            (Some(Value::Content(Content::text("x"))), None),
            (Some(Value::Array(vec![])), None),
        ] {
            let mut args = Args::positional(vec![Value::Array(vec![])]);
            args.named.insert("style".into(), Value::None);
            args.named.insert("title".into(), Value::None);
            if let Some(value) = &locale {
                args.named.insert("locale".into(), value.clone());
            }
            let Value::Content(Content::Bibliography(elem)) = native_bibliography(
                &mut EvalContext::new(),
                &args,
                &TestWorld::default(),
                test_file(),
            )
            .unwrap() else {
                panic!("expected bibliography");
            };
            assert_eq!(elem.locale.as_deref(), expected);
            assert!(elem.title.is_none());
            assert!(elem.style.is_none());
            assert!(elem.entries.is_empty());
        }
    }
    #[test]
    fn batch_f_bibliography_source_failure_precedes_locale_and_style() {
        let mut args = Args::positional(vec![Value::Int(7)]);
        args.named.insert("style".into(), Value::Str("missing.csl".into()));
        args.named.insert("locale".into(), Value::Bool(true));
        let errors = native_bibliography(
            &mut EvalContext::new(),
            &args,
            &TestWorld::default(),
            test_file(),
        )
        .unwrap_err();
        assert_eq!(
            crate::entities::source_result::described(&errors[0]),
            "ExpectedFound(path|string|bytes|array, integer)"
        );
    }
}

//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/structural/footnote.md
//! @prompt-hash 4f187f09
//! @layer L1
//! @updated 2026-08-13
//!
//! `footnote` — construção da nota (o render vive em `compiler/layout/footnote.rs`).
//!
//! Separado de `structural/flow.rs` em 2026-08-13: a fronteira anterior
//! estava sustentada por um cluster de co-mudança que não existia (artefacto
//! de atribuição da ferramenta). Fronteira nova medida no L0 deste nó.

use crate::compiler::eval::EvalContext;
use crate::compiler::stdlib::{
    found_diag, missing_arg_diag, unexpected_arg_diag, unexpected_named_diag,
};
use crate::entities::args::Args;
use crate::entities::content::Content;
use crate::entities::file_id::FileId;
use crate::entities::numbering::Numbering;
use crate::entities::source_result::SourceResult;
use crate::entities::span::Span;
use crate::entities::value::Value;

// ── Passo 157A (ADR-0060 Fase 2 sub-passo 1) — table minimal ────────────────

/// `footnote(body, numbering:?)` — emite `Content::Footnote { body, numbering }`.
/// Body posicional obrigatório (content ou string).
/// P502: `numbering` named opcional; uso no marcador scope-out per ADR-0054.
pub fn native_footnote(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    let mut reference = None;
    let body = match args.items.first() {
        Some(Value::Content(c)) => c.clone(),
        Some(Value::Str(s)) => Content::text(s.as_str()),
        Some(Value::Label(label)) => {
            reference = Some(label.clone());
            Content::Empty
        }
        Some(other) => {
            return Err(vec![found_diag(Span::detached(), &["content", "label"], other)])
        }
        None => return Err(vec![missing_arg_diag(Span::detached(), "body")]),
    };

    let mut numbering: Option<Numbering> = None;
    for (k, v) in args.named.iter() {
        match k.as_str() {
            "numbering" => {
                crate::compiler::stdlib::check_numbering_pattern(
                    v,
                    crate::compiler::stdlib::layout::named_value_span(args, "numbering"),
                )?;
                numbering = match v {
                    Value::Str(s) => Some(Numbering::Pattern(s.clone())),
                    Value::Func(f) => Some(Numbering::Func(f.clone())),
                    Value::None => None,
                    _ => {
                        return Err(vec![found_diag(
                            Span::detached(),
                            &["string", "function"],
                            v,
                        )])
                    }
                };
            }
            other => {
                return Err(vec![unexpected_named_diag(Span::detached(), other)]);
            }
        }
    }

    Ok(Value::Content(match reference {
        Some(label) => Content::footnote_reference(label, numbering),
        None => Content::footnote_with_numbering(body, numbering),
    }))
}

// ── P1473 — `footnote.entry(note, separator?, clearance?, gap?, indent?)` ──

/// `footnote.entry(note, separator?, clearance?, gap?, indent?)` — escopo
/// reduzido (construção sem realização). `note` é `Content` posicional
/// obrigatório (mesma coerção `Str → Content::text` de `footnote`). Os
/// quatro nomeados são opcionais (`separator: Content`, demais `Length`),
/// aceites e **preservados sem efeito de layout** — mesmo padrão já vigente
/// em `ListItemElem` para `marker_align`/`indent`/`tight`. `.realize()`
/// (link/superscript via `Counter`), `ShowSet` e
/// `compiler/layout/footnote.rs` não mudam nesta fatia — ver
/// `compiler/stdlib/structural/footnote.md` §P1473.
pub fn native_footnote_entry(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    use crate::entities::layout_types::Length;

    let note = match args.items.first() {
        Some(Value::Content(c)) => c.clone(),
        Some(Value::Str(s)) => Content::text(s.as_str()),
        Some(other) => {
            return Err(vec![found_diag(Span::detached(), &["content"], other)])
        }
        None => return Err(vec![missing_arg_diag(Span::detached(), "note")]),
    };
    if args.items.len() > 1 {
        return Err(vec![unexpected_arg_diag(Span::detached())]);
    }

    let mut separator: Option<Content> = None;
    let mut clearance: Option<Length> = None;
    let mut gap: Option<Length> = None;
    let mut indent: Option<Length> = None;
    for (k, v) in args.named.iter() {
        match k.as_str() {
            "separator" => {
                separator = match v {
                    Value::Content(c) => Some(c.clone()),
                    Value::None => None,
                    other => {
                        return Err(vec![found_diag(
                            Span::detached(),
                            &["content"],
                            other,
                        )]);
                    }
                };
            }
            "clearance" => clearance = Some(extract_entry_length(v)?),
            "gap" => gap = Some(extract_entry_length(v)?),
            "indent" => indent = Some(extract_entry_length(v)?),
            other => {
                return Err(vec![unexpected_named_diag(Span::detached(), other)]);
            }
        }
    }

    Ok(Value::Content(Content::footnote_entry(note, separator, clearance, gap, indent)))
}

fn extract_entry_length(
    v: &Value,
) -> SourceResult<crate::entities::layout_types::Length> {
    match v {
        Value::Length(l) => Ok(*l),
        other => Err(vec![crate::compiler::eval::rules::expected_length_error(
            other,
            Span::detached(),
        )]),
    }
}

// ── Passo 296 — `accent()` + `cancel()` math (P-math-accent-cancel) ──────
//
// **A.0.0 N=4 (HIV)**: features ausentes apesar de Tabela A.4
// marcar `parcial`. Materialização from-scratch. Padrão "variant
// rico" N=4 **preservado** (A.2 → (a) minimal; sem cosméticos
// `size`/`length`/`inverted`/`cross`/`angle`/`stroke`).

/// P1473 (Agente B) — contrato RED de `footnote.entry` (escopo reduzido:
/// construção sem realização). Fonte:
/// `lab/history/construction/records/00_nucleo/materialization/typst-passo-1473.md` +
/// `00_nucleo/prompts/core/compiler/stdlib/structural/footnote.md` §P1473 +
/// `00_nucleo/prompts/core/entities/elements/footnote_entry.md`. Escrito sem ver
/// a implementação (isolamento Agente A/B).
///
/// `Content::FootnoteEntry`/`FootnoteEntryElem` ainda não existem neste
/// baseline. Mesma estratégia de `figure_image.rs` §P1473: observáveis
/// internos via `Content::elem_name()`/`Content::plain_text()`/Debug
/// (métodos genéricos já exaustivamente casados sobre `Content`), nunca
/// referência directa à variante/entidade ainda inexistente — evita
/// quebrar a compilação do crate inteiro por causa de um tipo que só o
/// Agente A vai introduzir.
///
/// **Inferência marcada (ADR-0108):** o L0 não transcreve o texto exacto
/// das mensagens de `missing argument`/tipo errado para `footnote.entry`
/// (ao contrário de `figure.caption`, que as dá verbatim). Os testes de
/// diagnóstico abaixo assumem a convenção já uniforme nas rotas irmãs do
/// mesmo passo (`missing argument: note`, `expected content, found
/// <tipo>`, mesmo padrão de `list.item`/`figure.caption`). Seria refutado
/// por uma redação futura do L0 que documente um texto diferente — nesse
/// caso só estas duas asserções precisam de ajuste, não o resto do
/// ficheiro.
#[cfg(test)]
mod p1473_tests {
    use super::*;
    use crate::compiler::eval::eval_expression;
    use crate::entities::source_result::SourceResult;

    #[derive(Default)]
    struct NullWorld {
        library: crate::entities::world_types::Library,
        book: crate::entities::font_book::FontBook,
    }
    impl crate::contracts::world::World for NullWorld {
        fn library(&self) -> &crate::entities::world_types::Library {
            &self.library
        }
        fn book(&self) -> &crate::entities::font_book::FontBook {
            &self.book
        }
        fn main(&self) -> FileId {
            FileId::from_raw(std::num::NonZeroU16::new(1473).unwrap())
        }
        fn source(
            &self,
            _: FileId,
        ) -> crate::entities::world_types::FileResult<crate::entities::source::Source>
        {
            Err(crate::entities::world_types::FileError::NotFound(Default::default()))
        }
        fn file(
            &self,
            _: FileId,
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

    fn eval(src: &str) -> SourceResult<Value> {
        eval_expression(&NullWorld::default(), src).0
    }

    fn expect_ok(src: &str) -> Value {
        match eval(src) {
            Ok(v) => v,
            Err(errors) => panic!("{src}: esperava Ok, obteve Err({errors:?})"),
        }
    }

    fn expect_err_message(src: &str) -> String {
        match eval(src) {
            Err(errors) => {
                assert_eq!(
                    errors.len(),
                    1,
                    "{src}: esperava exactamente 1 diagnóstico, obteve {errors:?}"
                );
                crate::entities::source_result::described(&errors[0])
            }
            Ok(v) => panic!("{src}: esperava Err, obteve Ok({v:?})"),
        }
    }

    fn content_plain_text(src: &str) -> String {
        match expect_ok(src) {
            Value::Content(c) => c.plain_text(),
            other => panic!("{src}: esperava Value::Content, obteve {other:?}"),
        }
    }

    #[test]
    fn p1473_footnote_entry_type_is_function() {
        assert_eq!(expect_ok("type(footnote.entry) == function"), Value::Bool(true));
    }

    #[test]
    fn p1473_footnote_entry_constructs_note_only() {
        let value = expect_ok("footnote.entry([hello])");
        let Value::Content(content) = &value else {
            panic!("esperava Value::Content, obteve {value:?}");
        };
        assert_eq!(content.elem_name(), "footnote.entry");
        assert_eq!(content.plain_text(), content_plain_text("[hello]"));
        let debug = format!("{content:?}");
        for field in ["separator: None", "clearance: None", "gap: None", "indent: None"] {
            assert!(debug.contains(field), "{field} ausente em: {debug}");
        }
    }

    #[test]
    fn p1473_footnote_entry_constructs_with_all_four_named() {
        let value = expect_ok(
            "footnote.entry([hello], separator: [--], clearance: 2em, gap: 1em, indent: 0.5em)",
        );
        let Value::Content(content) = &value else {
            panic!("esperava Value::Content, obteve {value:?}");
        };
        let debug = format!("{content:?}");
        for field in
            ["separator: Some(", "clearance: Some(", "gap: Some(", "indent: Some("]
        {
            assert!(debug.contains(field), "{field} ausente em: {debug}");
        }
    }

    #[test]
    fn p1473_footnote_entry_missing_note() {
        // Inferência marcada (ver doc do módulo): convenção `missing
        // argument: <nome>` partilhada com `list.item`/`figure.caption`.
        assert_eq!(expect_err_message("footnote.entry()"), "MissingArgument(note)");
    }

    #[test]
    fn p1473_footnote_entry_wrong_type() {
        // Inferência marcada (ver doc do módulo): convenção `expected
        // content, found <tipo>` partilhada com `list.item`/`figure.caption`.
        assert_eq!(
            expect_err_message("footnote.entry(5)"),
            "ExpectedFound(content, integer)"
        );
    }

    #[test]
    fn footnote_accepts_label_bodies_and_numbering_functions() {
        let value = expect_ok("footnote(<fn>)");
        let Value::Content(Content::Footnote(note)) = &value else {
            panic!("esperava footnote, obteve {value:?}");
        };
        assert_eq!(note.reference, Some(crate::entities::label::Label("fn".to_owned())));
        let value = expect_ok("footnote(numbering: it => \"\", [asdf])");
        let Value::Content(Content::Footnote(note)) = &value else {
            panic!("esperava footnote, obteve {value:?}");
        };
        assert!(matches!(note.numbering, Some(Numbering::Func(_))));
        assert_eq!(note.reference, None);
        assert_eq!(
            expect_err_message("footnote(1)"),
            "ExpectedFound(content|label, integer)"
        );
        assert_eq!(
            expect_err_message("footnote(numbering: 1, [a])"),
            "ExpectedFound(string|function, integer)"
        );
    }

    #[test]
    fn p1473_footnote_parent_keeps_function_kind_and_direct_call() {
        assert_eq!(expect_ok("type(footnote) == function"), Value::Bool(true));
        eval("footnote([note text])")
            .unwrap_or_else(|e| panic!("chamada directa de footnote() regrediu: {e:?}"));
    }
}

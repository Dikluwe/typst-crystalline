//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/structural/mod.md
//! @prompt-hash f5bb3fb7
//! @layer L1
//! @updated 2026-10-06
//!
//! Funções nativas estruturais do stdlib. Extraído de `stdlib.rs` no
//! Passo 96.5 conforme ADR-0037.
//!
//! Fatiado em hub + nós por domínio conforme ADR-0109. Como em `eval/bindings`,
//! o hub não tem tabela de despacho — `structural.rs` era um agregado plano de
//! 50 nativas, chamadas por nome a partir de `stdlib/mod.rs`. O hub re-exporta e
//! aloja a suite de testes, que é transversal aos nós (um único `TestWorld`
//! partilhado).
//!
//! 2026-08-13: `flow` e `sectioning` desfeitos em 7 nós. As duas fronteiras
//! estavam sustentadas por clusters de co-mudança que não existiam (artefacto de
//! atribuição da ferramenta); a medição corrigida deixou `outline`+`lof`+`lot`
//! como único núcleo real e as outras cinco nativas sozinhas. Os nós são
//! achatados aqui, sem sub-hub: manter directórios `flow/` ou `sectioning/`
//! reafirmaria o agrupamento que a medição refutou.

mod bibliography;
mod divider;
mod document;
mod footnote;
mod heading;
pub(in crate::compiler) mod lists;
mod markup;
mod math;
mod outline;
mod par;
mod quote;
mod table_grid;
mod table_lines;
mod title;

#[path = "math_accent_tests.rs"]
mod math_accent_tests;

#[path = "math_cases_tests.rs"]
mod math_cases_tests;

#[path = "math_matrix_tests.rs"]
mod math_matrix_tests;

#[path = "math_lr_tests.rs"]
mod math_lr_tests;

#[path = "math_mid_tests.rs"]
mod math_mid_tests;

#[path = "math_norm_tests.rs"]
mod math_norm_tests;

#[path = "math_overbrace_tests.rs"]
mod math_overbrace_tests;

#[path = "math_overbracket_tests.rs"]
mod math_overbracket_tests;

mod math_abs_tests;
#[path = "math_overline_tests.rs"]
mod math_overline_tests;
#[path = "math_overparen_tests.rs"]
mod math_overparen_tests;
mod math_overshell_tests;
mod math_primes_tests;
mod math_round_tests;
mod math_stretch_tests;
mod math_underbrace_tests;
mod math_underbracket_tests;
mod math_underparen_tests;
mod math_undershell_tests;

pub(in crate::compiler) use math::equation::native_math_equation;

pub use bibliography::{native_bibliography, native_cite};
pub use divider::native_divider;
pub use document::{native_asset, native_document};
pub use footnote::{native_footnote, native_footnote_entry};
pub use heading::native_heading;
pub use lists::{
    native_enum, native_enum_item, native_list, native_list_item, native_terms,
    native_terms_item,
};
pub(in crate::compiler) use markup::{
    decode_raw_syntax, decode_raw_theme, raw_align, raw_syntax_sources, raw_theme_source,
};
pub use markup::{native_emph, native_link, native_raw, native_strong};
pub(crate) use math::abs::math_abs_from_args;
pub use math::accent::native_accent;
pub(in crate::compiler) use math::accent::symbol_accent_func;
pub(crate) use math::accent::{is_known_math_accent, math_accent_content};
pub(crate) use math::annotations::{
    math_overbrace_from_args, math_overbracket_from_args, math_overparen_from_args,
    math_overshell_from_args, math_underbrace_from_args, math_underbracket_from_args,
    math_underparen_from_args, math_undershell_from_args,
};
pub use math::cancel::native_cancel;
pub(crate) use math::cases::{
    apply_math_cases_option, math_cases_delim, MathCasesOptions,
};
#[cfg(test)]
pub use math::class::native_math_class;
pub(crate) use math::equation::{
    equation_alt, equation_content, equation_number_align, equation_supplement,
};
pub(crate) use math::lr::math_lr_from_args;
pub(crate) use math::lr::{is_callable_lr_symbol, lr_symbol_pair};
pub use math::make_math_module;
pub(in crate::compiler) use math::math_vec_delim;
pub(crate) use math::matrix::{apply_math_matrix_option, MathMatrixOptions};
pub(crate) use math::mid::math_mid_from_args;
pub(crate) use math::norm::math_norm_from_args;
pub use math::op::native_op;
pub(crate) use math::overline::math_overline_from_args;
pub(crate) use math::root::sqrt_content;
pub(crate) use math::round::math_round_from_args;
pub(crate) use math::stretch::math_stretch_from_args;
pub use math::underover::native_underover;
pub(crate) use math::{apply_math_vec_option, MathVecOptions};
pub(crate) use outline::realize_outline_entry_page;
pub use outline::{
    native_lof, native_lot, native_outline, native_outline_entry,
    native_outline_entry_body, native_outline_entry_indented, native_outline_entry_inner,
    native_outline_entry_page, native_outline_entry_prefix,
};
pub(in crate::compiler) use par::{check_first_line_indent, check_justification_limits};
pub use par::{native_par, native_par_line, native_parbreak};
pub use quote::native_quote;
pub(in crate::compiler) use table_grid::{
    declare_table, declared_table, insert_table_declarations, table_alignment,
    table_alignment_at,
};

pub use table_grid::{
    native_grid_cell, native_grid_footer, native_grid_header, native_table,
    native_table_cell, native_table_footer, native_table_header,
};
pub use table_lines::{
    native_grid_hline, native_grid_vline, native_table_hline, native_table_vline,
};
pub use title::native_title;

pub(in crate::compiler) use math::matrix::native_math_mat;

pub(in crate::compiler) use math::{
    native_math_attach, native_math_binom, native_math_cases,
    native_math_class_for_metadata, native_math_frac, native_math_limits, native_math_lr,
    native_math_mid, native_math_overbrace, native_math_overbracket,
    native_math_overline, native_math_overparen, native_math_overshell,
    native_math_primes, native_math_root, native_math_scripts, native_math_stretch,
    native_math_underbrace, native_math_underbracket, native_math_underline,
    native_math_underparen, native_math_undershell, native_math_vec,
};

#[cfg(test)]
mod tests {
    use super::*;

    use ecow::EcoString;

    use crate::entities::content::Content;

    use crate::compiler::eval::{EvalContext, EvalTarget};
    use crate::entities::args::Args;
    use crate::entities::bytes::Bytes as ValueBytes;
    use crate::entities::file_id::FileId;
    use crate::entities::font_book::FontBook;
    use crate::entities::source::Source;
    use crate::entities::source_result::SourceResult;
    use crate::entities::span::Span;
    use crate::entities::value::Value;
    use crate::entities::world_types::{
        Bytes, Datetime, FileError, FileResult, Font, Library,
    };
    use std::num::NonZeroU16;

    #[derive(Default)]
    struct NullWorld {
        library: Library,
        book: FontBook,
    }
    impl crate::contracts::world::World for NullWorld {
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

    fn test_file_id() -> FileId {
        FileId::from_raw(NonZeroU16::new(1).unwrap())
    }

    fn call_document(args: Args) -> SourceResult<Value> {
        let mut context = EvalContext::new();
        context.target = EvalTarget::Bundle;
        native_document(&mut context, &args, &NullWorld::default(), test_file_id())
    }

    fn call_asset(args: Args) -> SourceResult<Value> {
        native_asset(
            &mut EvalContext::new(),
            &args,
            &NullWorld::default(),
            test_file_id(),
        )
    }

    fn named_args(pairs: &[(&str, Value)]) -> Args {
        let mut args = Args::positional(vec![]);
        for (k, v) in pairs {
            args.named.insert((*k).into(), v.clone());
        }
        args
    }

    #[test]
    fn p1140_17_native_parbreak_contrato_de_argumentos() {
        let call = |args: &Args| {
            native_parbreak(
                &mut EvalContext::new(),
                args,
                &NullWorld::default(),
                test_file_id(),
            )
        };

        assert_eq!(
            call(&Args::positional(vec![])).unwrap(),
            Value::Content(Content::Parbreak),
        );
        let positional = call(&Args::positional(vec![Value::Int(1)])).unwrap_err();
        assert_eq!(
            crate::entities::source_result::described(&positional[0]),
            "UnexpectedArgument"
        );
        let named = call(&named_args(&[("foo", Value::Bool(true))])).unwrap_err();
        assert_eq!(
            crate::entities::source_result::described(&named[0]),
            "UnexpectedNamedArgument(foo)"
        );
    }

    fn document_args(named: &[(&str, Value)]) -> Args {
        let mut args = Args::positional(vec![
            Value::Str("a.pdf".into()),
            Value::Content(Content::text("Body")),
        ]);
        for (name, value) in named {
            args.named.insert((*name).into(), value.clone());
        }
        args
    }

    #[test]
    fn native_document_rejects_direct_construction_outside_bundle() {
        for target in [EvalTarget::Paged, EvalTarget::Html] {
            let mut context = EvalContext::new();
            context.target = target;
            let errors = native_document(
                &mut context,
                &document_args(&[]),
                &NullWorld::default(),
                test_file_id(),
            )
            .unwrap_err();
            assert_eq!(
                crate::entities::source_result::described(&errors[0]),
                "DocumentBundleOnly",
                "{target:?}"
            );
            assert!(
                errors[0]
                    .hints
                    .iter()
                    .any(|hint| hint.key == crate::entities::source_result::MessageKey::TryEnablingBundleTarget),
                "{target:?}: {errors:?}"
            );
        }
    }
    #[test]
    fn native_document_path_body_and_title_content() {
        let v = call_document(document_args(&[(
            "title",
            Value::Content(Content::text("Título")),
        )]))
        .unwrap();
        let Value::Content(Content::Document {
            path,
            body,
            title,
            author,
            date,
            keywords,
            ..
        }) = v
        else {
            panic!("esperado Content::Document, recebeu {:?}", v);
        };
        assert_eq!(path.as_str(), "/a.pdf");
        assert_eq!(body.plain_text(), "Body");
        assert_eq!(title.as_ref().map(|b| b.plain_text()), Some("Título".to_string()));
        assert!(author.is_empty());
        assert!(date.is_none());
        assert!(keywords.is_empty());
    }

    #[test]
    fn native_document_author_str() {
        let v = call_document(document_args(&[("author", Value::Str("Ana".into()))]))
            .unwrap();
        let Value::Content(Content::Document { author, .. }) = v else {
            panic!("esperado Document")
        };
        assert_eq!(author, vec![EcoString::from("Ana")]);
    }

    #[test]
    fn native_document_author_array() {
        let v = call_document(document_args(&[(
            "author",
            Value::Array(vec![Value::Str("Ana".into()), Value::Str("Bob".into())]),
        )]))
        .unwrap();
        let Value::Content(Content::Document { author, .. }) = v else {
            panic!("esperado Document")
        };
        assert_eq!(author, vec![EcoString::from("Ana"), EcoString::from("Bob")]);
    }

    #[test]
    fn native_document_keywords_str() {
        let v = call_document(document_args(&[("keywords", Value::Str("typst".into()))]))
            .unwrap();
        let Value::Content(Content::Document { keywords, .. }) = v else {
            panic!("esperado Document")
        };
        assert_eq!(keywords, vec![EcoString::from("typst")]);
    }

    #[test]
    fn native_document_keywords_array() {
        let v = call_document(document_args(&[(
            "keywords",
            Value::Array(vec![Value::Str("a".into()), Value::Str("b".into())]),
        )]))
        .unwrap();
        let Value::Content(Content::Document { keywords, .. }) = v else {
            panic!("esperado Document")
        };
        assert_eq!(keywords, vec![EcoString::from("a"), EcoString::from("b")]);
    }

    #[test]
    fn native_document_date() {
        let dt = Datetime::new_date(2026, 6, 22).unwrap();
        let v = call_document(document_args(&[("date", Value::Datetime(dt))])).unwrap();
        let Value::Content(Content::Document { date, .. }) = v else {
            panic!("esperado Document")
        };
        assert_eq!(date, Some(dt));
    }

    #[test]
    fn native_document_requires_path_and_body_and_preserves_metadata_defaults() {
        let missing_path = call_document(Args::positional(vec![])).unwrap_err();
        assert_eq!(
            crate::entities::source_result::described(&missing_path[0]),
            "MissingArgument(path)"
        );
        let missing_body =
            call_document(Args::positional(vec![Value::Str("a.pdf".into())]))
                .unwrap_err();
        assert_eq!(
            crate::entities::source_result::described(&missing_body[0]),
            "MissingArgument(body)"
        );

        let v = call_document(document_args(&[])).unwrap();
        let Value::Content(Content::Document { title, author, date, keywords, .. }) = v
        else {
            panic!("esperado Document")
        };
        assert!(title.is_none());
        assert!(author.is_empty());
        assert!(date.is_none());
        assert!(keywords.is_empty());
    }

    #[test]
    fn native_document_rejects_unknown_named() {
        let errors =
            call_document(document_args(&[("foo", Value::Str("x".into()))])).unwrap_err();
        assert_eq!(
            crate::entities::source_result::described(&errors[0]),
            "UnexpectedNamedArgument(foo)"
        );
    }

    #[test]
    fn native_document_rejects_bad_author_type() {
        let errors =
            call_document(document_args(&[("author", Value::Int(1))])).unwrap_err();
        assert_eq!(
            crate::entities::source_result::described(&errors[0]),
            "ExpectedFound(string|array, integer)"
        );
    }

    #[test]
    fn native_asset_path_positional_and_bytes_intact() {
        let args = Args::positional(vec![
            Value::Str("logo.png".into()),
            Value::Bytes(ValueBytes::new(vec![0, 255, 10])),
        ]);
        let v = call_asset(args).unwrap();
        let Value::Content(Content::Asset { path, data, .. }) = v else {
            panic!("esperado Asset")
        };
        assert_eq!(path.as_str(), "/logo.png");
        assert_eq!(data.as_ref(), &[0, 255, 10]);
    }

    #[test]
    fn native_asset_path_named_is_rejected() {
        let mut args = Args::positional(vec![Value::Str("font.ttf".into())]);
        args.named.insert("path".into(), Value::Str("other.ttf".into()));
        args.items.push(Value::Str("payload".into()));
        let errors = call_asset(args).unwrap_err();
        assert_eq!(
            crate::entities::source_result::described(&errors[0]),
            "PositionalNamed(path)"
        );
    }

    #[test]
    fn native_asset_kind_explicit_is_rejected() {
        let mut args =
            Args::positional(vec![Value::Str("x".into()), Value::Str("payload".into())]);
        args.named.insert("kind".into(), Value::Str("custom".into()));
        let errors = call_asset(args).unwrap_err();
        assert_eq!(
            crate::entities::source_result::described(&errors[0]),
            "UnexpectedNamedArgument(kind)"
        );
    }

    #[test]
    fn native_asset_unknown_extension_preserves_utf8_data() {
        let args = Args::positional(vec![
            Value::Str("file.xyz".into()),
            Value::Str("café".into()),
        ]);
        let v = call_asset(args).unwrap();
        let Value::Content(Content::Asset { path, data, .. }) = v else {
            panic!("esperado Asset")
        };
        assert_eq!(path.as_str(), "/file.xyz");
        assert_eq!(data.as_ref(), "café".as_bytes());
    }

    #[test]
    fn native_asset_rejects_missing_path_data_and_bad_path_type() {
        let missing_path = call_asset(Args::positional(vec![])).unwrap_err();
        assert_eq!(
            crate::entities::source_result::described(&missing_path[0]),
            "MissingArgument(path)"
        );
        let missing_data =
            call_asset(Args::positional(vec![Value::Str("x".into())])).unwrap_err();
        assert_eq!(
            crate::entities::source_result::described(&missing_data[0]),
            "MissingArgument(data)"
        );
        let bad_path = call_asset(Args::positional(vec![
            Value::Int(1),
            Value::Str("payload".into()),
        ]))
        .unwrap_err();
        assert_eq!(
            crate::entities::source_result::described(&bad_path[0]),
            "ExpectedFound(string, integer)"
        );
    }

    fn call_heading(args: Args) -> SourceResult<Value> {
        native_heading(
            &mut EvalContext::new(),
            &args,
            &NullWorld::default(),
            test_file_id(),
        )
    }

    // ── P806 — `native_par` ───────────────────────────────────────────────

    fn call_par(args: Args) -> SourceResult<Value> {
        native_par(&mut EvalContext::new(), &args, &NullWorld::default(), test_file_id())
    }

    #[test]
    fn p806_par_body_content_preserva_elemento() {
        // O constructor conserva a identidade de par e o conteúdo.
        let args = Args::positional(vec![Value::Content(Content::text("abc"))]);
        let v = call_par(args).unwrap();
        let Value::Content(c) = v else {
            panic!("esperado Content, recebeu {:?}", v);
        };
        assert!(matches!(c, Content::Par { .. }));
        assert_eq!(c.plain_text(), "abc");
    }

    #[test]
    fn p806_par_body_str_convertida() {
        let args = Args::positional(vec![Value::Str("abc".into())]);
        let v = call_par(args).unwrap();
        let Value::Content(c) = v else {
            panic!("esperado Content, recebeu {:?}", v);
        };
        assert!(matches!(c, Content::Par { .. }));
        assert_eq!(c.plain_text(), "abc");
    }

    #[test]
    fn p806_par_leading_embrulha_styled_custom() {
        // `leading:` viaja pelo mesmo canal custom do `#set par(leading:)`.
        use crate::entities::layout_types::Length;
        let mut args = Args::positional(vec![Value::Content(Content::text("abc"))]);
        args.named.insert("leading".into(), Value::Length(Length::pt(20.0)));
        let v = call_par(args).unwrap();
        let Value::Content(Content::Styled(styled)) = v else {
            panic!("esperado Content::Styled, recebeu {:?}", v);
        };
        assert!(matches!(styled.body, Content::Par { .. }));
        assert_eq!(styled.body.plain_text(), "abc");
    }

    #[test]
    fn p806_par_justify_transportado() {
        // A opção lexical é transportada sem perder o texto do body.
        let mut args = Args::positional(vec![Value::Content(Content::text("abc"))]);
        args.named.insert("justify".into(), Value::Bool(true));
        let v = call_par(args).unwrap();
        let Value::Content(Content::Styled(c)) = v else {
            panic!("esperado Content, recebeu {:?}", v);
        };
        assert!(matches!(c.body, Content::Par { .. }));
        assert_eq!(c.body.plain_text(), "abc");
        assert!(c
            .styles
            .delta()
            .custom
            .iter()
            .any(|(k, v)| k == "par.justify" && v == &Value::Bool(true)));
    }

    #[test]
    fn p806_par_sem_body_erro_literal_vanilla() {
        let args = Args::positional(vec![]);
        let err = call_par(args).unwrap_err();
        assert_eq!(
            crate::entities::source_result::described(&err[0]),
            "MissingArgument(body)"
        );
    }

    #[test]
    fn p806_par_tipo_errado_erro_expected_content() {
        let args = Args::positional(vec![Value::Int(5)]);
        let err = call_par(args).unwrap_err();
        assert_eq!(
            crate::entities::source_result::described(&err[0]),
            "ExpectedFound(content, integer)"
        );
    }

    #[test]
    fn p806_par_named_desconhecido_erro() {
        let mut args = Args::positional(vec![Value::Content(Content::text("abc"))]);
        args.named.insert("foo".into(), Value::Int(1));
        let err = call_par(args).unwrap_err();
        assert_eq!(
            crate::entities::source_result::described(&err[0]),
            "UnexpectedNamedArgument(foo)"
        );
    }

    #[test]
    fn native_heading_sem_numbering_emite_heading_simples() {
        let args = Args::positional(vec![
            Value::Int(1),
            Value::Content(Content::text("Título")),
        ]);
        let v = call_heading(args).unwrap();
        let Value::Content(Content::Heading(h)) = v else {
            panic!("esperado Content::Heading, recebeu {:?}", v);
        };
        assert_eq!(h.level, 1);
        assert_eq!(h.body.plain_text(), "Título");
    }

    #[test]
    fn native_heading_com_numbering_emite_styled() {
        let mut args = Args::positional(vec![Value::Int(2), Value::Str("Sub".into())]);
        args.named.insert("numbering".into(), Value::Str("1.1".into()));
        let v = call_heading(args).unwrap();
        let Value::Content(Content::Styled(styled)) = v else {
            panic!("esperado Content::Styled, recebeu {:?}", v);
        };
        assert!(matches!(&styled.body, Content::Heading(h) if h.level == 2));
        let custom = &styled.styles.delta().custom;
        assert!(
            custom
                .iter()
                .any(|(k, v)| k == "heading.numbering" && matches!(v, Value::Bool(true))),
            "gate heading.numbering deve estar activo"
        );
        assert!(
            custom.iter().any(|(k, v)| k == "heading.numbering.pattern"
                && matches!(v, Value::Str(s) if s == "1.1")),
            "pattern deve ser transportado na chain"
        );
    }

    #[test]
    fn native_heading_rejeita_level_fora_do_range() {
        let args =
            Args::positional(vec![Value::Int(0), Value::Content(Content::text("X"))]);
        assert!(call_heading(args).is_err());
    }

    #[test]
    fn native_heading_rejeita_body_invalido() {
        let args = Args::positional(vec![Value::Int(1), Value::Int(42)]);
        assert!(call_heading(args).is_err());
    }

    #[test]
    fn native_heading_outlined_false_mantem_bookmarked_auto() {
        let mut args =
            Args::positional(vec![Value::Int(1), Value::Content(Content::text("X"))]);
        args.named.insert("outlined".into(), Value::Bool(false));
        let v = call_heading(args).unwrap();
        let Value::Content(Content::Heading(h)) = v else {
            panic!("esperado Content::Heading, recebeu {:?}", v);
        };
        assert!(!h.outlined);
        assert_eq!(h.bookmarked, None, "bookmarked deve ficar auto (None)");
        assert!(!h.is_bookmarked(), "bookmarked efectivo segue outlined");
    }

    #[test]
    fn native_heading_bookmarked_false_mantem_outlined_true() {
        let mut args =
            Args::positional(vec![Value::Int(1), Value::Content(Content::text("X"))]);
        args.named.insert("bookmarked".into(), Value::Bool(false));
        let v = call_heading(args).unwrap();
        let Value::Content(Content::Heading(h)) = v else {
            panic!("esperado Content::Heading, recebeu {:?}", v);
        };
        assert!(h.outlined, "outlined default deve permanecer true");
        assert_eq!(h.bookmarked, Some(false));
        assert!(!h.is_bookmarked());
    }

    #[test]
    fn native_heading_outlined_false_bookmarked_true_separados() {
        let mut args =
            Args::positional(vec![Value::Int(1), Value::Content(Content::text("X"))]);
        args.named.insert("outlined".into(), Value::Bool(false));
        args.named.insert("bookmarked".into(), Value::Bool(true));
        let v = call_heading(args).unwrap();
        let Value::Content(Content::Heading(h)) = v else {
            panic!("esperado Content::Heading, recebeu {:?}", v);
        };
        assert!(!h.outlined);
        assert_eq!(h.bookmarked, Some(true));
        assert!(h.is_bookmarked());
    }

    #[test]
    fn native_heading_rejeita_outlined_nao_bool() {
        let mut args =
            Args::positional(vec![Value::Int(1), Value::Content(Content::text("X"))]);
        args.named.insert("outlined".into(), Value::Int(1));
        assert!(call_heading(args).is_err());
    }

    // ── Testes native_list / native_enum (P470) ──────────────────────────────

    fn call_list(args: Args) -> SourceResult<Value> {
        native_list(&mut EvalContext::new(), &args, &NullWorld::default(), test_file_id())
    }

    fn call_enum(args: Args) -> SourceResult<Value> {
        native_enum(&mut EvalContext::new(), &args, &NullWorld::default(), test_file_id())
    }

    fn container(
        result: SourceResult<Value>,
    ) -> std::sync::Arc<crate::entities::elements::terms::TermsElem> {
        match result {
            Ok(Value::Content(Content::Terms(e))) => e,
            other => panic!("esperado conjunto, obteve {other:?}"),
        }
    }

    #[test]
    fn list_sem_itens_devolve_empty() {
        let e = container(call_list(Args::positional(vec![])));
        assert_eq!((e.kind.name(), e.children().len()), ("list", 0));
    }

    #[test]
    fn list_dois_itens_sem_marker() {
        let args = Args::positional(vec![
            Value::Content(Content::text("a")),
            Value::Content(Content::text("b")),
        ]);
        let e = container(call_list(args));
        assert_eq!(e.children().len(), 2);
        assert!(e.children().iter().all(|item| matches!(item, Content::ListItem(_))));
        assert_eq!(e.lexical("marker"), None);
    }

    #[test]
    fn list_com_marker_custom() {
        let mut named = indexmap::IndexMap::default();
        named.insert("marker".into(), Value::Str("→".into()));
        let args = Args {
            occurrences: None,
            items: vec![Value::Content(Content::text("x"))],
            named,
            span: Span::detached(),
        };
        let e = container(call_list(args));
        assert_eq!(e.lexical("marker"), Some(&Value::Content(Content::text("→"))));
    }

    #[test]
    fn list_marker_invalido_retorna_erro() {
        let mut named = indexmap::IndexMap::default();
        named.insert("marker".into(), Value::Int(1));
        let args = Args {
            occurrences: None,
            items: vec![Value::Content(Content::text("x"))],
            named,
            span: Span::detached(),
        };
        assert!(call_list(args).is_err());
    }

    #[test]
    fn list_named_desconhecido_retorna_erro() {
        let mut named = indexmap::IndexMap::default();
        named.insert("foo".into(), Value::Int(1));
        let args = Args {
            occurrences: None,
            items: vec![],
            named,
            span: Span::detached(),
        };
        assert!(call_list(args).is_err());
    }

    #[test]
    fn enum_sem_itens_devolve_empty() {
        let e = container(call_enum(Args::positional(vec![])));
        assert_eq!((e.kind.name(), e.children().len()), ("enum", 0));
    }

    #[test]
    fn enum_dois_itens_sem_numbering() {
        let args = Args::positional(vec![
            Value::Content(Content::text("a")),
            Value::Content(Content::text("b")),
        ]);
        let e = container(call_enum(args));
        let chain = crate::entities::style_chain::StyleChain::default_chain();
        assert_eq!(crate::compiler::realize::lists::numbers(&e, &chain), [1, 2]);
        assert_eq!(e.lexical("numbering"), None);
    }

    #[test]
    fn enum_com_lower_alpha() {
        let mut named = indexmap::IndexMap::default();
        named.insert("numbering".into(), Value::Str("a)".into()));
        let args = Args {
            occurrences: None,
            items: vec![
                Value::Content(Content::text("x")),
                Value::Content(Content::text("y")),
            ],
            named,
            span: Span::detached(),
        };
        let e = container(call_enum(args));
        assert_eq!(e.lexical("numbering"), Some(&Value::Str("a)".into())));
    }

    #[test]
    fn enum_numbering_invalido_retorna_erro() {
        let mut named = indexmap::IndexMap::default();
        named.insert("numbering".into(), Value::Int(1));
        let args = Args {
            occurrences: None,
            items: vec![Value::Content(Content::text("x"))],
            named,
            span: Span::detached(),
        };
        assert!(call_enum(args).is_err());
    }

    #[test]
    fn enum_named_desconhecido_retorna_erro() {
        let mut named = indexmap::IndexMap::default();
        named.insert("foo".into(), Value::Int(1));
        let args = Args {
            occurrences: None,
            items: vec![],
            named,
            span: Span::detached(),
        };
        assert!(call_enum(args).is_err());
    }

    // ── Testes P505 — indentação e tight em list/enums ───────────────────────

    #[test]
    fn list_indent_body_indent_tight_sao_propagados() {
        use crate::entities::layout_types::Length;
        let mut named = indexmap::IndexMap::default();
        named.insert("indent".into(), Value::Length(Length::em(1.5)));
        named.insert("body-indent".into(), Value::Length(Length::em(0.5)));
        named.insert("tight".into(), Value::Bool(false));
        let args = Args {
            occurrences: None,
            items: vec![Value::Content(Content::text("a"))],
            named,
            span: Span::detached(),
        };
        let e = container(call_list(args));
        assert_eq!(e.lexical("indent"), Some(&Value::Length(Length::em(1.5))));
        assert_eq!(e.lexical("body-indent"), Some(&Value::Length(Length::em(0.5))));
        assert_eq!(e.lexical("tight"), Some(&Value::Bool(false)));
    }

    #[test]
    fn list_indent_invalido_retorna_erro() {
        let mut named = indexmap::IndexMap::default();
        named.insert("indent".into(), Value::Str("x".into()));
        let args = Args {
            occurrences: None,
            items: vec![Value::Content(Content::text("a"))],
            named,
            span: Span::detached(),
        };
        assert!(call_list(args).is_err());
    }

    #[test]
    fn list_body_indent_invalido_retorna_erro() {
        let mut named = indexmap::IndexMap::default();
        named.insert("body-indent".into(), Value::Int(1));
        let args = Args {
            occurrences: None,
            items: vec![Value::Content(Content::text("a"))],
            named,
            span: Span::detached(),
        };
        assert!(call_list(args).is_err());
    }

    #[test]
    fn list_tight_invalido_retorna_erro() {
        let mut named = indexmap::IndexMap::default();
        named.insert("tight".into(), Value::Int(1));
        let args = Args {
            occurrences: None,
            items: vec![Value::Content(Content::text("a"))],
            named,
            span: Span::detached(),
        };
        assert!(call_list(args).is_err());
    }

    #[test]
    fn enum_indent_body_indent_tight_sao_propagados() {
        use crate::entities::layout_types::Length;
        let mut named = indexmap::IndexMap::default();
        named.insert("indent".into(), Value::Length(Length::em(1.5)));
        named.insert("body-indent".into(), Value::Length(Length::em(0.5)));
        named.insert("tight".into(), Value::Bool(false));
        let args = Args {
            occurrences: None,
            items: vec![Value::Content(Content::text("a"))],
            named,
            span: Span::detached(),
        };
        let e = container(call_enum(args));
        assert_eq!(e.lexical("indent"), Some(&Value::Length(Length::em(1.5))));
        assert_eq!(e.lexical("body-indent"), Some(&Value::Length(Length::em(0.5))));
        assert_eq!(e.lexical("tight"), Some(&Value::Bool(false)));
    }

    #[test]
    fn enum_indent_invalido_retorna_erro() {
        let mut named = indexmap::IndexMap::default();
        named.insert("indent".into(), Value::Str("x".into()));
        let args = Args {
            occurrences: None,
            items: vec![Value::Content(Content::text("a"))],
            named,
            span: Span::detached(),
        };
        assert!(call_enum(args).is_err());
    }

    #[test]
    fn enum_start_maior_que_um_propaga_numeracao() {
        let mut named = indexmap::IndexMap::default();
        named.insert("start".into(), Value::Int(3));
        let args = Args {
            occurrences: None,
            items: vec![Value::Content(Content::text("a"))],
            named,
            span: Span::detached(),
        };
        let e = container(call_enum(args));
        let chain = crate::entities::style_chain::StyleChain::default_chain();
        assert_eq!(crate::compiler::realize::lists::numbers(&e, &chain), [3]);
    }

    // ── Passo 512 — grid/table hline/vline ───────────────────────────────────

    fn call_grid_hline(args: Args) -> SourceResult<Value> {
        native_grid_hline(
            &mut EvalContext::new(),
            &args,
            &NullWorld::default(),
            test_file_id(),
        )
    }

    fn call_table_hline(args: Args) -> SourceResult<Value> {
        native_table_hline(
            &mut EvalContext::new(),
            &args,
            &NullWorld::default(),
            test_file_id(),
        )
    }

    fn call_grid_vline(args: Args) -> SourceResult<Value> {
        native_grid_vline(
            &mut EvalContext::new(),
            &args,
            &NullWorld::default(),
            test_file_id(),
        )
    }

    fn call_table_vline(args: Args) -> SourceResult<Value> {
        native_table_vline(
            &mut EvalContext::new(),
            &args,
            &NullWorld::default(),
            test_file_id(),
        )
    }

    #[test]
    fn grid_hline_defaults() {
        let v = call_grid_hline(Args::positional(vec![])).unwrap();
        if let Value::Content(Content::GridHLine(e)) = v {
            assert_eq!(e.start, 0);
            assert_eq!(e.end, None);
            // Without `y` the line follows the automatic position.
            assert_eq!(e.row, usize::MAX);
            assert_eq!(e.position.as_str(), "auto");
            assert_eq!(
                e.stroke.as_ref().expect("stroke default").thickness,
                crate::entities::layout_types::Length::pt(1.0)
            );
        } else {
            panic!("esperado GridHLine");
        }
    }

    #[test]
    fn grid_hline_position_bottom_alignment() {
        use crate::entities::layout_types::{Align2D, VAlign};
        let mut args = Args::positional(vec![]);
        args.named.insert(
            "position".into(),
            Value::Align(Align2D { h: None, v: Some(VAlign::Bottom) }),
        );
        let v = call_grid_hline(args).unwrap();
        if let Value::Content(Content::GridHLine(e)) = v {
            assert_eq!(e.position.as_str(), "bottom");
        } else {
            panic!("esperado GridHLine");
        }
    }

    #[test]
    fn grid_vline_defaults() {
        let v = call_grid_vline(Args::positional(vec![])).unwrap();
        if let Value::Content(Content::GridVLine(e)) = v {
            assert_eq!(e.start, 0);
            assert_eq!(e.end, None);
            // Without `x` the line follows the automatic position.
            assert_eq!(e.col, usize::MAX);
            // Grid lines package — the default vline position is `start`.
            assert_eq!(e.position.as_str(), "start");
        } else {
            panic!("esperado GridVLine");
        }
    }

    #[test]
    fn table_hline_defaults() {
        let v = call_table_hline(Args::positional(vec![])).unwrap();
        if let Value::Content(Content::TableHLine(e)) = v {
            assert_eq!(e.start, 0);
            assert_eq!(e.end, None);
            // Without `y` the line follows the automatic position.
            assert_eq!(e.row, usize::MAX);
            assert_eq!(e.position.as_str(), "auto");
        } else {
            panic!("esperado TableHLine");
        }
    }

    #[test]
    fn table_vline_defaults() {
        let v = call_table_vline(Args::positional(vec![])).unwrap();
        if let Value::Content(Content::TableVLine(e)) = v {
            assert_eq!(e.start, 0);
            assert_eq!(e.end, None);
            // Without `x` the line follows the automatic position.
            assert_eq!(e.col, usize::MAX);
            // Grid lines package — the default vline position is `start`.
            assert_eq!(e.position.as_str(), "start");
        } else {
            panic!("esperado TableVLine");
        }
    }

    /// **P895** (Parte B — catálogo de terceiros) — `math.op(...)` deve
    /// resolver ao mesmo `native_op` já registado no scope global (`op(...)`
    /// bare), não apenas no scope global — vanilla reexpõe a função também
    /// como `math.op`.
    #[test]
    fn p895_math_op_existe_no_modulo_math() {
        let module = match make_math_module() {
            Value::Module(m) => m,
            other => {
                panic!("make_math_module() deve devolver Value::Module, obteve {other:?}")
            }
        };
        let op = module.scope().get("op");
        assert!(
            matches!(op, Some(Value::Func(_))),
            "math.op deve existir como Value::Func, obteve {op:?}"
        );
    }

    // Current-pin cast: eleven public names including diacritic.
    // Four other internal names remain rejected; historical tests archived.

    const CAST_ARGS: &str = "\"normal\"|\"punctuation\"|\"opening\"|\"closing\"|\"fence\"|\"large\"|\"relation\"|\"unary\"|\"binary\"|\"vary\"|\"diacritic\"";

    fn call_class(args: Args) -> SourceResult<Value> {
        native_math_class(
            &mut EvalContext::new(),
            &args,
            &NullWorld::default(),
            test_file_id(),
        )
    }

    fn class_args(class: Value) -> Args {
        Args {
            occurrences: None,
            items: vec![class, Value::Str("x".into())],
            named: indexmap::IndexMap::default(),
            span: Span::detached(),
        }
    }

    #[test]
    fn p825a_accepts_current_eleven_class_domain() {
        for name in [
            "normal",
            "punctuation",
            "opening",
            "closing",
            "fence",
            "large",
            "relation",
            "unary",
            "binary",
            "vary",
            "diacritic",
        ] {
            assert!(
                call_class(class_args(Value::Str(name.into()))).is_ok(),
                "{name} deve ser aceite (cast vanilla)"
            );
        }
    }

    #[test]
    fn p825a_rejeita_variantes_internas_fora_do_cast() {
        for name in ["alphabetic", "glyph-part", "space", "special"] {
            let err = call_class(class_args(Value::Str(name.into())))
                .expect_err(&format!("{name} deve ser rejeitado (cast vanilla)"));
            assert_eq!(
                crate::entities::source_result::described(&err[0]),
                format!("Expected({CAST_ARGS})"),
                "{name}: string fora do domínio não leva sufixo found"
            );
        }
    }

    #[test]
    fn p825a_nome_desconhecido_tem_mesmo_erro_de_cast() {
        let err = call_class(class_args(Value::Str("banana".into()))).unwrap_err();
        assert_eq!(
            crate::entities::source_result::described(&err[0]),
            format!("Expected({CAST_ARGS})")
        );
    }

    #[test]
    fn p825a_arg_nao_string_reporta_tipo_vanilla() {
        // Current native cast retains the integer type suffix.
        let err = call_class(class_args(Value::Int(3))).unwrap_err();
        assert_eq!(
            crate::entities::source_result::described(&err[0]),
            format!("ExpectedFound({CAST_ARGS}, integer)")
        );
    }
    #[test]
    fn break_policy_native_par_validates_and_transports_justify() {
        let mut args = Args::positional(vec![Value::Content(Content::text("x"))]);
        args.named.insert("justify".into(), Value::Bool(true));
        let Value::Content(Content::Styled(s)) = call_par(args.clone()).unwrap() else {
            panic!("policy not captured")
        };
        assert!(s
            .styles
            .delta()
            .custom
            .iter()
            .any(|(k, v)| k == "par.justify" && v == &Value::Bool(true)));
        assert_eq!(s.body.plain_text(), "x");
        args.named.insert("justify".into(), Value::Int(1));
        assert_eq!(
            crate::entities::source_result::described(&call_par(args).unwrap_err()[0]),
            "ExpectedFound(boolean, integer)"
        );
    }

    #[test]
    fn break_policy_native_par_checks_strategy_without_claiming_optimization() {
        for value in
            [Value::Auto, Value::Str("simple".into()), Value::Str("optimized".into())]
        {
            let mut args = Args::positional(vec![Value::Content(Content::text("x"))]);
            args.named.insert("linebreaks".into(), value);
            assert_eq!(
                match call_par(args).unwrap() {
                    Value::Content(c) => c.plain_text(),
                    _ => panic!("content expected"),
                },
                "x"
            );
        }
        let mut args = Args::positional(vec![Value::Content(Content::text("x"))]);
        args.named.insert("linebreaks".into(), Value::Str("nonsense".into()));
        assert_eq!(
            crate::entities::source_result::described(&call_par(args).unwrap_err()[0]),
            "Expected(\"simple\"|\"optimized\"|auto)"
        );
    }
}

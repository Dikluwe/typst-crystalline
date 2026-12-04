//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/layout/repeat.md
//! @prompt-hash 9fa59eae
//! @layer L1
//! @updated 2026-09-30
//!
//! Comportamento de `stdlib/layout::repeat`.

use super::*;

/// `repeat(body, gap: ?, justify: true)` → `Content::Repeat`.
///
/// **Primeira aplicação Fase 3** declarada em ADR-0061. Caso de uso
/// primário: TOC dot leaders `#box(width: 1fr, repeat[.])`.
///
/// **Atributos** (paridade vanilla `RepeatElem`):
/// - `body` posicional obrigatório (Content ou Str).
/// - `gap: Length`/`Float`/`Int` (em pt). Ausente == zero (padrão
///   Smart→Option N=6 da série).
/// - `justify: bool`. Default **`true`** (paridade vanilla;
///   distribuição de espaço residual diferida per ADR-0054).
///
/// Gap accepts signed Length values. Complete flow repetition is owned by
/// `compiler/layout/repeat.rs`; this constructor preserves the source payload.
pub fn native_repeat(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    let body = match args.items.first() {
        Some(Value::Content(c)) => c.clone(),
        Some(Value::Str(s)) => Content::text(s.as_str()),
        Some(other) => return Err(found_diags(args.span, &["content"], other)),
        None => return Err(missing_arg_diags(args.span, "body")),
    };

    let mut gap: Option<Length> = None;
    let mut justify: bool = true; // default vanilla

    for (key, value) in args.named.iter() {
        match key.as_str() {
            "gap" => {
                let len = extract_length(value)
                    .ok_or_else(|| found_length_diags(args.span, &["length"], value))?;
                gap = Some(len);
            }
            "justify" => match value {
                Value::Bool(b) => justify = *b,
                other => return Err(found_diags(args.span, &["boolean"], other)),
            },
            other => return Err(unexpected_named_diags(args.span, other)),
        }
    }

    Ok(crate::compiler::stdlib::with_given(
        Value::Content(Content::repeat(body, gap, justify)),
        "repeat",
        args,
    ))
}

/// **P218 helper** — extrai `count: usize` posicional obrigatório
/// para `native_columns`. Rejeita `count = 0` (paridade `NonZeroUsize`
/// vanilla per ADR-0054 graded).
///
/// Distinto de `extract_length` (Length) e `extract_usize_or_none_min`
/// (P157B; named opcional). N=1 pós-P218; promoção a helper público
/// diferida a N=2-3 reuso.
pub(crate) fn extract_count(args: &Args, fn_name: &str) -> SourceResult<usize> {
    match args.items.first() {
        Some(Value::Int(n)) => {
            if *n < 1 {
                let _ = fn_name;
                return Err(key_diags(
                    args.span,
                    MessageKey::NumberMustBePositive,
                    vec![],
                ));
            }
            Ok(*n as usize)
        }
        Some(other) => Err(found_diags(args.span, &["integer"], other)),
        None => Err(missing_arg_diags(args.span, "count")),
    }
}

#[cfg(test)]
mod nested_inline_repeat_native_tests {
    use super::*;
    use crate::contracts::world::World;
    use crate::entities::{
        font_book::FontBook,
        source::Source,
        world_types::{Bytes, Datetime, FileError, FileResult, Font, Library},
    };

    #[derive(Default)]
    struct TestWorld {
        library: Library,
        book: FontBook,
    }
    impl World for TestWorld {
        fn library(&self) -> &Library {
            &self.library
        }
        fn book(&self) -> &FontBook {
            &self.book
        }
        fn main(&self) -> FileId {
            FileId::from_raw(std::num::NonZeroU16::new(1).unwrap())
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

    #[test]
    fn nested_inline_repeat_native_preserves_signed_gap_and_default_justify() {
        let world = TestWorld::default();
        let mut args = Args::positional(vec![Value::Str("X".into())]);
        args.named.insert("gap".into(), Value::Length(Length::pt(-1.0)));
        let value = native_repeat(&mut EvalContext::new(), &args, &world, world.main())
            .expect("signed Length gap is accepted by the ratified oracle");
        let Value::Content(Content::Repeat(repeated)) = value else {
            panic!("expected Repeat content")
        };
        assert_eq!(repeated.gap, Some(Length::pt(-1.0)));
        assert!(repeated.justify);
        assert_eq!(repeated.body.plain_text(), "X");
    }
}

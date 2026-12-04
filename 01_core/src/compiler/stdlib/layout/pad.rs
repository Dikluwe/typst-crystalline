//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/layout/pad.md
//! @prompt-hash 2b3ecfbd
//! @layer L1
//! @updated 2026-09-30
//!
//! Comportamento de `stdlib/layout::pad`.

use super::*;

/// `pad(body, left: ?, right: ?, top: ?, bottom: ?, x: ?, y: ?, rest: ?)`
/// → `Content::Pad`.
///
/// Resolve a precedência vanilla: específico (`left`/`right`/`top`/`bottom`) >
/// eixo (`x` cobre left+right; `y` cobre top+bottom) > `rest` (cobre os
/// quatro lados). Lados não especificados ficam `None` (P156L refino;
/// per ADR-0064 Caso C — `None` ↔ default vanilla zero, resolvido em
/// momento de uso no Layouter).
///
/// `body` posicional obrigatório (Content ou Str).
/// Padding negativo rejeitado por agora (perfil ADR-0054 graded; vanilla
/// aceita-o mas a semântica em cristalino fica para passo posterior).
pub fn native_pad(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    let all = args.items.iter().position(|v| {
        matches!(v, Value::Length(_) | Value::Ratio(_) | Value::Relative(_))
    });
    let mut items = args.items.iter().enumerate().filter(|(i, _)| Some(*i) != all);
    let body = match items.next().map(|(_, v)| v) {
        Some(Value::Content(c)) => c.clone(),
        Some(Value::Str(s)) => Content::text(s.as_str()),
        Some(Value::Symbol(symbol)) => Content::Symbol(symbol.value.clone()),
        Some(Value::None) => Content::empty(),
        Some(other) => return Err(found_diags(args.span, &["content"], other)),
        None => return Err(missing_arg_diags(args.span, "body")),
    };

    let sides = match all {
        Some(index) if !args.named.contains_key("rest") => {
            let mut named = args.clone();
            named.named.insert("rest".into(), args.items[index].clone());
            extract_sides_lengths(&named, "pad")?
        }
        _ => extract_sides_lengths(args, "pad")?,
    };

    Ok(Value::Content(Content::pad(body, sides)))
}

#[cfg(test)]
mod value_cast_parity_tests {
    use crate::entities::value::Value;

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
            crate::entities::file_id::FileId::from_raw(
                std::num::NonZeroU16::new(1).unwrap(),
            )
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

    fn evaluate(expression: &str) -> Value {
        crate::compiler::eval::eval_expression(&TestWorld::default(), expression)
            .0
            .unwrap_or_else(|errors| panic!("{expression}: {errors:?}"))
    }

    fn holds(expression: &str) {
        assert_eq!(evaluate(expression), Value::Bool(true), "{expression}");
    }

    #[test]
    fn pad_takes_a_positional_padding() {
        holds("type(pad(10pt, right: 20pt)[x]) == content");
        holds("type(pad(50%)[x]) == content");
    }
}

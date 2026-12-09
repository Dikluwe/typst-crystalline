//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/layout/spacing.md
//! @prompt-hash 633fdc00
//! @layer L1
//! @updated 2026-09-30
//!
//! Comportamento de `stdlib/layout::spacing`.

use super::*;

/// Resolve `weak: bool` em named args (ou default false). Erro hard se
/// tipo não-bool.
pub(crate) fn extract_weak(args: &Args, fn_name: &str) -> SourceResult<(bool, bool)> {
    match args.named.get("weak") {
        Some(Value::Bool(b)) => Ok((*b, true)),
        Some(other) => {
            let _ = fn_name;
            Err(found_diags(args.span, &["boolean"], other))
        }
        None => Ok((false, false)),
    }
}

/// Lógica partilhada por `native_h` e `native_v`:
/// extrai `amount` (posicional obrigatório), valida não-negativo,
/// resolve `weak`. Aceita Length, Float (interpretado em pt) ou Int (idem)
/// per `extract_length`. **P842 (#38)**: aceita também `Fraction`
/// (`Spacing::Fractional`, paridade vanilla `layout/spacing.rs`) — quem
/// não suporta fração (`v()` neste passo) rejeita no caller.
pub(crate) fn build_spacing(
    args: &Args,
    fn_name: &str,
    valid_named: &[&str],
) -> SourceResult<(crate::entities::elements::h_space::Spacing, bool, bool)> {
    use crate::entities::elements::h_space::Spacing;
    // amount posicional obrigatório
    let amount = match args.items.first() {
        Some(Value::Fraction(fr)) => Spacing::Fractional(*fr),
        Some(v) => Spacing::Absolute(extract_length(v).ok_or_else(|| {
            found_diags(Span::detached(), &["relative length", "fraction"], v)
        })?),
        None => return Err(missing_arg_diags(Span::detached(), "amount")),
    };

    // Validação: rejeitar named args desconhecidos.
    for key in args.named.keys() {
        if !valid_named.contains(&key.as_str()) {
            return Err(unexpected_named_diags(Span::detached(), key));
        }
    }

    let (weak, weak_explicit) = extract_weak(args, fn_name)?;

    Ok((amount, weak, weak_explicit))
}

/// `h(amount, weak: false)` → `Content::HSpace`.
///
/// `amount` Length ou Fraction posicional obrigatório. **P842 (#38)** —
/// `Fraction` aceite (paridade vanilla medida em `temp/p842/l7_h_*.typ`:
/// `#h(1fr)` distribui o espaço restante da linha proporcionalmente);
/// antes era rejeitado ("h() espera amount como length, recebeu
/// fraction"). `weak` armazenado mas comportamento de collapse adiado
/// neste passo (perfil ADR-0054 graded).
pub fn native_h(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    use crate::entities::elements::h_space::Spacing;
    let (amount, weak, weak_explicit) = build_spacing(args, "h", &["weak"])?;
    Ok(Value::Content(match amount {
        Spacing::Absolute(l) => {
            Content::h_space_with_weak_presence(l, weak, weak_explicit)
        }
        Spacing::Fractional(fr) => {
            Content::h_space_fraction_with_weak_presence(fr, weak, weak_explicit)
        }
    }))
}

/// `v(amount, weak: false)` → `Content::VSpace`.
///
/// Análogo a `native_h`, produz spacing primitive vertical.
/// **P842 (#38)**: `Fraction` continua rejeitado aqui (distribuição
/// vertical fracionária é outro mecanismo — scope-out registado no
/// relatório de P842); a mensagem pré-P842 preserva-se verbatim.
pub fn native_v(
    ctx: &mut EvalContext,
    args: &Args,
    world: &dyn crate::contracts::world::World,
    current_file: FileId,
) -> SourceResult<Value> {
    use crate::entities::elements::h_space::Spacing;
    let (amount, weak, weak_explicit) = build_spacing(args, "v", &["weak"])?;
    match amount {
        Spacing::Absolute(l) => Ok(Value::Content(Content::v_space_with_weak_presence(
            l,
            weak,
            weak_explicit,
        ))),
        // A fractional `v` takes its share of the remaining region exactly as
        // a fractional block without spacing does in the language.
        Spacing::Fractional(fr) => {
            let mut block = Args::positional(vec![]);
            block.span = args.span;
            block.named.insert("height".into(), Value::Fraction(fr));
            block.named.insert("above".into(), Value::Length(Length::ZERO));
            block.named.insert("below".into(), Value::Length(Length::ZERO));
            let mut value = super::native_block(ctx, &block, world, current_file)?;
            if let Value::Content(Content::Block(block)) = &mut value {
                std::sync::Arc::make_mut(block).fractions.spacing = Some(weak);
            }
            Ok(value)
        }
    }
}

/// `linebreak(justify: false)` — P1140.10.
///
/// Este passo materializa constructor e presença do campo. A diferença de
/// layout quando `justify` é true pertence explicitamente ao P1140.11.
pub fn native_linebreak(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    if !args.items.is_empty() {
        return Err(unexpected_arg_diags(args.span));
    }

    for key in args.named.keys() {
        if key.as_str() != "justify" {
            return Err(unexpected_named_diags(args.span, key));
        }
    }

    let (justify, justify_explicit) = match args.named.get("justify") {
        Some(Value::Bool(value)) => (*value, true),
        Some(other) => return Err(found_diags(args.span, &["boolean"], other)),
        None => (false, false),
    };

    Ok(Value::Content(Content::linebreak_with_justify_presence(
        justify,
        justify_explicit,
    )))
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
    fn h_accepts_a_relative_amount_with_negative_absolute_part() {
        holds("type(h(100% - 3em)) == content");
    }

    #[test]
    fn h_and_v_accept_negative_amounts() {
        holds("type(h(-0.14em)) == content");
        holds("type(h(-1fr)) == content");
        holds("type(v(-1fr)) == content");
        holds("type(h(-2pt)) == content");
    }

    #[test]
    fn fractional_v_keeps_its_weakness_for_flow() {
        for (expression, weak) in [("v(1fr, weak: true)", true), ("v(2fr)", false)] {
            match evaluate(expression) {
                Value::Content(crate::entities::content::Content::Block(block)) => {
                    assert_eq!(block.fractions.spacing, Some(weak), "{expression}");
                }
                other => panic!("{expression}: {other:?}"),
            }
        }
    }
}

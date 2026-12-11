//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/structural/math/vector.md
//! @prompt-hash b8eec9de
//! @layer L1
//! @updated 2026-10-16
//!
//! Constructor, casts e opções da nativa `math.vec`.

use crate::compiler::eval::EvalContext;
use crate::compiler::stdlib::{found_diag, found_text_diag, unexpected_named_diag};
use crate::entities::args::Args;
use crate::entities::content::Content;
use crate::entities::elements::math_vec::MathVecExplicit;
use crate::entities::file_id::FileId;
use crate::entities::layout_types::{HAlign, Length};
use crate::entities::rel::Rel;
use crate::entities::source_result::SourceResult;
use crate::entities::span::Span;
use crate::entities::value::Value;

/// Valores cascatiáveis do construtor canónico de `math.vec`.
#[derive(Debug, Clone, Copy)]
pub(crate) struct MathVecOptions {
    pub delim: (char, char),
    pub align: HAlign,
    pub gap: Rel<Length>,
    pub explicit: MathVecExplicit,
}

impl Default for MathVecOptions {
    fn default() -> Self {
        Self {
            delim: ('(', ')'),
            align: HAlign::Center,
            gap: Rel { rel: 0.0, abs: Length::em(0.2) },
            explicit: MathVecExplicit::default(),
        }
    }
}

/// The delimiter cast of matrices, with an absent side as `'\0'`.
pub(in crate::compiler) fn math_vec_delim(
    value: &Value,
    span: Span,
) -> SourceResult<(char, char)> {
    let (open, close) = super::cases::math_cases_delim(value, span)?;
    Ok((open.unwrap_or('\0'), close.unwrap_or('\0')))
}

/// Aplica um named de `math.vec`; set rules usam `explicit = false`.
pub(crate) fn apply_math_vec_option(
    options: &mut MathVecOptions,
    name: &str,
    value: &Value,
    span: Span,
    explicit: bool,
) -> SourceResult<()> {
    match name {
        "delim" => {
            options.delim = math_vec_delim(value, span)?;
            options.explicit.delim |= explicit;
        }
        "align" => {
            let Value::Align(align) = value else {
                return Err(vec![found_diag(span, &["alignment"], value)]);
            };
            let Some(horizontal) = align.h.filter(|_| align.v.is_none()) else {
                return Err(vec![found_text_diag(
                    span,
                    &["`start`", "`left`", "`center`", "`right`", "`end`"],
                    &crate::compiler::eval::repr::repr_value(value),
                )]);
            };
            options.align = horizontal;
            options.explicit.align |= explicit;
        }
        "gap" => {
            options.gap = match value {
                Value::Relative(gap) => *gap,
                Value::Ratio(gap) => Rel { rel: gap.get(), abs: Length::ZERO },
                Value::Length(gap) => Rel { rel: 0.0, abs: *gap },
                other => return Err(vec![found_diag(span, &["relative length"], other)]),
            };
            options.explicit.gap |= explicit;
        }
        other => return Err(vec![unexpected_named_diag(span, other)]),
    }
    Ok(())
}

pub(crate) fn math_vec_content(
    children: Vec<Content>,
    options: MathVecOptions,
) -> Content {
    Content::math_vec_full(
        children,
        options.delim,
        options.align,
        options.gap,
        options.explicit,
    )
}

/// `math.vec(..children, delim:, align:, gap:)`.
pub fn native_math_vec(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    let mut children = Vec::with_capacity(args.items.len());
    for value in &args.items {
        let child = super::casts::math_lr_content_value(value, args.span)?;
        children.push(child);
    }

    let mut options = MathVecOptions::default();
    for (name, value) in &args.named {
        let span = crate::compiler::stdlib::layout::named_value_span(args, name);
        apply_math_vec_option(&mut options, name, value, span, true)?;
    }
    Ok(Value::Content(math_vec_content(children, options)))
}

#[cfg(test)]
mod p1292_c_vec_tests {
    use super::*;
    use crate::entities::layout_types::Ratio;

    #[test]
    fn pure_ratio_gap_converte_zero_e_dez_porcento() {
        for (percent, expected) in [(0.0, 0.0), (10.0, 0.1)] {
            let mut options = MathVecOptions::default();
            apply_math_vec_option(
                &mut options,
                "gap",
                &Value::Ratio(Ratio::from_percent(percent)),
                Span::detached(),
                true,
            )
            .expect("ratio puro deve converter para relative length");
            assert_eq!(options.gap.rel, expected);
            assert!(options.gap.abs.is_zero());
            assert!(options.explicit.gap);
        }
    }
}

//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/shell/cli/page_range.md
//! @prompt-hash 8df646ec
//! @layer L2
//! @updated 2026-12-03
//!
//! `--pages` argument parsing (ADR-0109 atomization of `shell/cli.md`).

use std::num::NonZeroUsize;
use std::str::FromStr;

use typst_core::entities::document_format_options::PageRange;
use typst_core::entities::source_result::{Message, MessageKey};

use crate::catalog::Locale;

/// **P1468** — newtype de L2 que hospeda `impl FromStr` para `--pages`,
/// reproduzindo exatamente o algoritmo `split('-').map(trim)` do vanilla
/// ratificado (`typst-cli/src/args.rs:779-813`), incluindo
/// `parse_page_number`. Reexporta `PageRange` de L1 (`entities::
/// document_format_options`) só como o carrier tipado do intervalo já
/// parseado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct PageRangeArg(pub(super) PageRange);

/// An argument value the command line rejects: a keyed message that clap shows
/// through `Display`, in English (ADR-0133).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArgumentError(MessageKey);

impl std::fmt::Display for ArgumentError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&crate::catalog::render_message(&Message::plain(self.0), Locale::En))
    }
}

impl std::error::Error for ArgumentError {}

impl FromStr for PageRangeArg {
    type Err = ArgumentError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.split('-').map(str::trim).collect::<Vec<_>>().as_slice() {
            [] | [""] => Err(ArgumentError(MessageKey::PageRangeEmpty)),
            [single_page] => {
                let page_number = pages_arg_parse_page_number(single_page)?;
                Ok(PageRangeArg(PageRange::at(page_number)))
            }
            ["", ""] => Err(ArgumentError(MessageKey::PageRangeNeedsBound)),
            [start, ""] => Ok(PageRangeArg(PageRange {
                start: Some(pages_arg_parse_page_number(start)?),
                end: None,
            })),
            ["", end] => Ok(PageRangeArg(PageRange {
                start: None,
                end: Some(pages_arg_parse_page_number(end)?),
            })),
            [start, end] => {
                let start = pages_arg_parse_page_number(start)?;
                let end = pages_arg_parse_page_number(end)?;
                if start > end {
                    Err(ArgumentError(MessageKey::PageRangeEndBeforeStart))
                } else {
                    Ok(PageRangeArg(PageRange { start: Some(start), end: Some(end) }))
                }
            }
            [_, _, _, ..] => Err(ArgumentError(MessageKey::PageRangeSingleHyphen)),
        }
    }
}

/// Espelha `parse_page_number` do vanilla (`typst-cli/src/args.rs:806-813`).
fn pages_arg_parse_page_number(value: &str) -> Result<NonZeroUsize, ArgumentError> {
    if value == "0" {
        Err(ArgumentError(MessageKey::PageNumbersStartAtOne))
    } else {
        NonZeroUsize::from_str(value)
            .map_err(|_| ArgumentError(MessageKey::InvalidPageNumber))
    }
}

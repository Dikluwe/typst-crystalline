//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/shell/cli/page_range.md
//! @prompt-hash cb606d43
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
/// through `Display`, in the locale the parser was built for (ADR-0133;
/// English through `FromStr`, which has no locale).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArgumentError {
    key: MessageKey,
    locale: Locale,
}

impl ArgumentError {
    fn new(key: MessageKey, locale: Locale) -> Self {
        Self { key, locale }
    }
}

impl std::fmt::Display for ArgumentError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&crate::catalog::render_message(&Message::plain(self.key), self.locale))
    }
}

impl std::error::Error for ArgumentError {}

impl FromStr for PageRangeArg {
    type Err = ArgumentError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::parse(value, Locale::En)
    }
}

impl PageRangeArg {
    /// Parse one `--pages` token; an error message is rendered in `locale`.
    pub(super) fn parse(value: &str, locale: Locale) -> Result<Self, ArgumentError> {
        match value.split('-').map(str::trim).collect::<Vec<_>>().as_slice() {
            [] | [""] => Err(ArgumentError::new(MessageKey::PageRangeEmpty, locale)),
            [single_page] => {
                let page_number = pages_arg_parse_page_number(single_page, locale)?;
                Ok(PageRangeArg(PageRange::at(page_number)))
            }
            ["", ""] => Err(ArgumentError::new(MessageKey::PageRangeNeedsBound, locale)),
            [start, ""] => Ok(PageRangeArg(PageRange {
                start: Some(pages_arg_parse_page_number(start, locale)?),
                end: None,
            })),
            ["", end] => Ok(PageRangeArg(PageRange {
                start: None,
                end: Some(pages_arg_parse_page_number(end, locale)?),
            })),
            [start, end] => {
                let start = pages_arg_parse_page_number(start, locale)?;
                let end = pages_arg_parse_page_number(end, locale)?;
                if start > end {
                    Err(ArgumentError::new(MessageKey::PageRangeEndBeforeStart, locale))
                } else {
                    Ok(PageRangeArg(PageRange { start: Some(start), end: Some(end) }))
                }
            }
            [_, _, _, ..] => Err(ArgumentError::new(MessageKey::PageRangeSingleHyphen, locale)),
        }
    }
}

/// Espelha `parse_page_number` do vanilla (`typst-cli/src/args.rs:806-813`).
fn pages_arg_parse_page_number(
    value: &str,
    locale: Locale,
) -> Result<NonZeroUsize, ArgumentError> {
    if value == "0" {
        Err(ArgumentError::new(MessageKey::PageNumbersStartAtOne, locale))
    } else {
        NonZeroUsize::from_str(value)
            .map_err(|_| ArgumentError::new(MessageKey::InvalidPageNumber, locale))
    }
}

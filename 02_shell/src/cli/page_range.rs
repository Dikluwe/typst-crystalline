//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/shell/cli/page_range.md
//! @prompt-hash 6fab737e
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
        f.write_str(&crate::catalog::render_message(
            &Message::plain(self.key),
            self.locale,
        ))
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
            [_, _, _, ..] => {
                Err(ArgumentError::new(MessageKey::PageRangeSingleHyphen, locale))
            }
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

#[cfg(test)]
mod tests {
    use clap::Parser;
    use typst_core::entities::document_format_options::{PageRange, PageRanges};

    use crate::catalog::Locale;

    use super::super::args::HtmlSerialization;
    use super::super::intent::compile_intent;
    use super::super::test_support::compile_args_for;
    use super::super::{localized_command, Args};

    fn single_page_ranges(n: usize) -> PageRanges {
        let p = std::num::NonZeroUsize::new(n).unwrap();
        PageRanges::new(vec![PageRange { start: Some(p), end: Some(p) }])
    }

    #[test]
    fn p1468_pages_absent_is_none_in_args_and_intent() {
        let compile = compile_args_for(&["typst", "compile", "in.typ"]);
        assert_eq!(compile.pages, None);
        let intent = compile_intent(
            compile,
            HtmlSerialization::Crystalline,
            false,
            None,
            Locale::En,
        );
        assert_eq!(intent.pages, None);
    }

    #[test]
    fn p1468_pages_single_token_parses_single_page_range() {
        let compile = compile_args_for(&["typst", "compile", "in.typ", "--pages=3"]);
        let intent = compile_intent(
            compile,
            HtmlSerialization::Crystalline,
            false,
            None,
            Locale::En,
        );
        assert_eq!(intent.pages, Some(single_page_ranges(3)));
    }

    #[test]
    fn p1468_pages_closed_range_parses_start_and_end() {
        let compile = compile_args_for(&["typst", "compile", "in.typ", "--pages=2-5"]);
        let intent = compile_intent(
            compile,
            HtmlSerialization::Crystalline,
            false,
            None,
            Locale::En,
        );
        assert_eq!(
            intent.pages,
            Some(PageRanges::new(vec![PageRange {
                start: Some(std::num::NonZeroUsize::new(2).unwrap()),
                end: Some(std::num::NonZeroUsize::new(5).unwrap()),
            }]))
        );
    }

    #[test]
    fn p1468_pages_open_at_end_parses_start_only() {
        let compile = compile_args_for(&["typst", "compile", "in.typ", "--pages=3-"]);
        let intent = compile_intent(
            compile,
            HtmlSerialization::Crystalline,
            false,
            None,
            Locale::En,
        );
        assert_eq!(
            intent.pages,
            Some(PageRanges::new(vec![PageRange {
                start: Some(std::num::NonZeroUsize::new(3).unwrap()),
                end: None,
            }]))
        );
    }

    #[test]
    fn p1468_pages_open_at_start_parses_end_only() {
        let compile = compile_args_for(&["typst", "compile", "in.typ", "--pages=-2"]);
        let intent = compile_intent(
            compile,
            HtmlSerialization::Crystalline,
            false,
            None,
            Locale::En,
        );
        assert_eq!(
            intent.pages,
            Some(PageRanges::new(vec![PageRange {
                start: None,
                end: Some(std::num::NonZeroUsize::new(2).unwrap()),
            }]))
        );
    }

    #[test]
    fn p1468_pages_multiple_tokens_with_space_are_trimmed() {
        let compile = compile_args_for(&["typst", "compile", "in.typ", "--pages=1, 2"]);
        let intent = compile_intent(
            compile,
            HtmlSerialization::Crystalline,
            false,
            None,
            Locale::En,
        );
        assert_eq!(
            intent.pages,
            Some(PageRanges::new(vec![
                PageRange {
                    start: Some(std::num::NonZeroUsize::new(1).unwrap()),
                    end: Some(std::num::NonZeroUsize::new(1).unwrap()),
                },
                PageRange {
                    start: Some(std::num::NonZeroUsize::new(2).unwrap()),
                    end: Some(std::num::NonZeroUsize::new(2).unwrap()),
                },
            ]))
        );
    }

    #[test]
    fn p1468_pages_compile_watch_and_alias_all_accept_the_flag() {
        for command in ["compile", "watch", "w"] {
            let compile = compile_args_for(&["typst", command, "in.typ", "--pages=2"]);
            assert!(compile.pages.is_some(), "{command}");
            let intent = compile_intent(
                compile,
                HtmlSerialization::Crystalline,
                false,
                None,
                Locale::En,
            );
            assert_eq!(intent.pages, Some(single_page_ranges(2)), "{command}");
        }
    }

    #[test]
    fn p1468_pages_seven_schema_negatives_use_cli_specific_messages() {
        let cases = [
            ("", "page range must not be empty"),
            ("1--3", "page range must have a single hyphen"),
            ("-", "page range must have start or end"),
            ("abc", "not a valid page number"),
            ("0", "page numbers start at one"),
            // Mensagem CLI-only, DIFERENTE da versão documental
            // ("start of page range cannot be larger than end") —
            // `shell/cli.md` P1468 confirma que são dois pontos de
            // validação distintos, não o mesmo texto reaproveitado.
            ("3-1", "page range must end at a page after the start"),
        ];

        for (token, expected) in cases {
            let argv = ["typst", "compile", "in.typ", &format!("--pages={token}")];
            let error = Args::try_parse_from(argv)
                .expect_err(&format!("token {token:?} deveria falhar"));
            assert!(
                error.to_string().contains(expected),
                "token {token:?}: esperava {expected:?}; erro: {error}"
            );
        }
    }

    #[test]
    fn adr0133_pages_errors_follow_the_locale_of_the_command() {
        let message = |locale: Locale| {
            localized_command(locale)
                .try_get_matches_from(["typst", "compile", "in.typ", "--pages=0"])
                .expect_err("page 0 is rejected")
                .to_string()
        };
        assert!(
            message(Locale::En).contains("page numbers start at one"),
            "{}",
            message(Locale::En)
        );
        let pt = message(Locale::PtBr);
        assert!(pt.contains("invalid value '0' for '--pages <PAGES>'"), "{pt}");
        assert!(pt.contains("os números de página começam em um"), "{pt}");
        assert!(localized_command(Locale::PtBr)
            .try_get_matches_from(["typst", "watch", "in.typ", "--pages=3-1"])
            .expect_err("reversed range is rejected")
            .to_string()
            .contains("invalid value '3-1'"));
    }
}

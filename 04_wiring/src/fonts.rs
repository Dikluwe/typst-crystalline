//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/wiring/fonts.md
//! @prompt-hash 4104e5bf
//! @layer L4
//! @updated 2026-09-26

use super::diagnostics::{self, write_error};
use typst_core::entities::source_result::{Message, MessageKey};
use std::io::Write;
use std::process::ExitCode;
use typst_shell::cli::FontsIntent;

pub(super) fn run_fonts(intent: FontsIntent) -> std::io::Result<ExitCode> {
    let locale = intent.locale;
    let entries =
        typst_infra::fonts::inventory_fonts(
            &intent.font_paths,
            intent.include_system,
            intent.include_embedded,
        )
            .into_iter()
            .map(|entry| typst_shell::fonts::FontDisplayEntry {
                family: entry.family,
                path: entry.path,
                index: entry.index,
                style: entry.style,
                weight: entry.weight,
                stretch: entry.stretch,
                embedded: entry.embedded,
            })
            .collect::<Vec<_>>();
    let output = typst_shell::fonts::format_fonts(&entries, intent.variants);
    if let Err(error) = std::io::stdout().lock().write_all(output.as_bytes()) {
        write_error(
            locale,
            &Message::new(MessageKey::FailedToWriteFontList, vec![diagnostics::os_error(&error)]),
            &[],
        )?;
        return Ok(ExitCode::from(2));
    }
    Ok(ExitCode::SUCCESS)
}

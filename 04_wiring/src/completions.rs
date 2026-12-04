//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/wiring/completions.md
//! @prompt-hash 96652cf5
//! @layer L4
//! @updated 2026-09-26

use super::diagnostics::{self, write_error};
use std::io::Write;
use std::process::ExitCode;
use typst_core::entities::source_result::{Message, MessageKey};
use typst_shell::cli::CompletionsIntent;

pub(super) fn run_completions(intent: CompletionsIntent) -> std::io::Result<ExitCode> {
    let locale = intent.locale;
    let output = typst_shell::completions::generate(intent.shell);
    if let Err(error) = std::io::stdout().lock().write_all(&output) {
        write_error(
            locale,
            &Message::new(
                MessageKey::FailedToWriteCompletions,
                vec![diagnostics::os_error(&error)],
            ),
            &[],
        )?;
        return Ok(ExitCode::from(2));
    }
    Ok(ExitCode::SUCCESS)
}

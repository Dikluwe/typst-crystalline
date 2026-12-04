//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/wiring/query.md
//! @prompt-hash 153f16dd
//! @layer L4
//! @updated 2026-10-06

use super::diagnostics::prepare;
use super::diagnostics::{self, write_error, write_stderr};
use std::io::{Read, Write};
use std::path::Path;
use std::process::ExitCode;
use typst_core::contracts::world::World;
use typst_core::entities::source_result::{Message, MessageArg, MessageKey, Severity};
use typst_infra::query_helpers::CompiledQueryError;
use typst_infra::world::{SystemWorld, SystemWorldError};
use typst_shell::cli::{self, QueryIntent};

pub(super) fn run_query(intent: QueryIntent) -> std::io::Result<ExitCode> {
    let locale = intent.locale;
    let (world, source) = if intent.input == Path::new("-") {
        let mut text = String::new();
        if let Err(error) = std::io::stdin().lock().read_to_string(&mut text) {
            write_error(
                locale,
                &Message::new(
                    MessageKey::FailedToReadStdin,
                    vec![diagnostics::os_error(&error)],
                ),
                &[],
            )?;
            return Ok(ExitCode::from(2));
        }
        let root = match std::env::current_dir() {
            Ok(root) => root,
            Err(error) => {
                write_error(
                    locale,
                    &Message::new(
                        MessageKey::FailedToDetermineCwd,
                        vec![diagnostics::os_error(&error)],
                    ),
                    &[],
                )?;
                return Ok(ExitCode::from(2));
            }
        };
        let world = SystemWorld::for_stdin(root, text)
            .with_fonts_and_system(&[])
            .with_custom_ca(intent.cert_path.clone());
        let source = match world.source(world.main()) {
            Ok(source) => source,
            Err(error) => {
                write_error(locale, &error.message(), &[])?;
                return Ok(ExitCode::from(2));
            }
        };
        (world, source)
    } else {
        let root = intent
            .input
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        let Some(main) = intent.input.file_name() else {
            write_error(
                locale,
                &Message::new(
                    MessageKey::InputPathNeedsFileName,
                    vec![MessageArg::Text(intent.input.display().to_string())],
                ),
                &[],
            )?;
            return Ok(ExitCode::from(2));
        };
        let world = match SystemWorld::new(root, main) {
            Ok(world) => world
                .with_fonts_and_system(&[])
                .with_custom_ca(intent.cert_path.clone()),
            Err(SystemWorldError::MainNotFound(_)) => {
                write_error(
                    locale,
                    &Message::new(
                        MessageKey::InputFileNotFound,
                        vec![MessageArg::Text(intent.input.display().to_string())],
                    ),
                    &[],
                )?;
                return Ok(ExitCode::from(1));
            }
            Err(error) => {
                write_error(locale, &error.message(), &[])?;
                return Ok(ExitCode::from(2));
            }
        };
        let source = match world.source(world.main()) {
            Ok(source) => source,
            Err(error) => {
                write_error(locale, &error.message(), &[])?;
                return Ok(ExitCode::from(2));
            }
        };
        (world, source)
    };
    let (result, warnings) = typst_infra::query_helpers::query_compiled_elements(
        &world,
        &source,
        &intent.selector,
    );
    let elements = match result {
        Ok(elements) => elements,
        Err(CompiledQueryError::Compilation(errors)) => {
            let (error_text, mut metadata_errors) =
                prepare(&world, &errors, &intent.input, intent.colored, false, locale);
            let (warning_text, warning_errors) =
                prepare(&world, &warnings, &intent.input, intent.colored, false, locale);
            metadata_errors.extend(warning_errors);
            write_stderr(&format!("{error_text}{warning_text}"))?;
            write_deprecation(&intent)?;
            if !metadata_errors.is_empty() {
                for error in metadata_errors {
                    write_diagnostic_metadata_error(locale, &error)?;
                }
                return Ok(ExitCode::from(2));
            }
            return Ok(ExitCode::from(1));
        }
        Err(CompiledQueryError::Retrieval(message)) => {
            write_error(locale, &message, &[])?;
            return Ok(ExitCode::from(1));
        }
        // ADR-0133: the diagnostics' text comes from the L2 catalog.
        Err(CompiledQueryError::Selector(errors)) => {
            write_error(
                locale,
                &Message::new(
                    MessageKey::FailedToEvaluateSelector,
                    vec![MessageArg::Joined(messages_of(&errors))],
                ),
                &[],
            )?;
            return Ok(ExitCode::from(1));
        }
        Err(CompiledQueryError::Evaluation(errors)) => {
            write_error(
                locale,
                &Message::new(
                    MessageKey::JoinedMessages,
                    vec![MessageArg::Joined(messages_of(&errors))],
                ),
                &[],
            )?;
            return Ok(ExitCode::from(1));
        }
    };
    let bytes = match cli::serialize_query_with_format(
        &elements,
        intent.field.as_deref(),
        intent.one,
        intent.pretty,
        intent.format,
    ) {
        Ok(bytes) => bytes,
        Err(error) => {
            write_stderr(&error.report(locale))?;
            return Ok(ExitCode::from(1));
        }
    };
    let (warning_text, metadata_errors) =
        prepare(&world, &warnings, &intent.input, intent.colored, false, locale);
    if !metadata_errors.is_empty() {
        write_stderr(&warning_text)?;
        write_deprecation(&intent)?;
        for error in metadata_errors {
            write_diagnostic_metadata_error(locale, &error)?;
        }
        return Ok(ExitCode::from(2));
    }
    if let Err(error) = std::io::stdout().lock().write_all(&bytes) {
        write_error(
            locale,
            &Message::new(
                MessageKey::FailedToWriteQueryOutput,
                vec![diagnostics::os_error(&error)],
            ),
            &[],
        )?;
        return Ok(ExitCode::from(2));
    }
    write_stderr(&warning_text)?;
    write_deprecation(&intent)?;
    Ok(ExitCode::SUCCESS)
}

/// The warning that `typst query` is deprecated, with its migration hint and
/// the blank line that ends it.
fn write_deprecation(intent: &QueryIntent) -> std::io::Result<()> {
    let mut report = typst_shell::diagnostic::format_cli_report(
        Severity::Warning,
        &Message::plain(MessageKey::QueryDeprecated),
        &[cli::query_deprecation_hint(intent)],
        intent.locale,
    );
    report.push('\n');
    write_stderr(&report)
}

/// `failed to acquire diagnostic metadata: <reason>` for a file error.
pub(super) fn write_diagnostic_metadata_error(
    locale: typst_shell::catalog::Locale,
    error: &typst_core::entities::world_types::FileError,
) -> std::io::Result<()> {
    write_error(
        locale,
        &Message::new(
            MessageKey::FailedToAcquireDiagnosticMetadata,
            vec![diagnostics::file_error(error)],
        ),
        &[],
    )
}

/// The messages of several diagnostics on one line, rendered by L2.
/// The messages of `errors`, for L2 to render joined with `, `.
fn messages_of(
    errors: &[typst_core::entities::source_result::SourceDiagnostic],
) -> Vec<Message> {
    errors.iter().map(|error| error.message.clone()).collect()
}

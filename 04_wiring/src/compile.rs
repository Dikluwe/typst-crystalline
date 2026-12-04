//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/wiring/compile.md
//! @prompt-hash cd7a5bd9
//! @layer L4
//! @updated 2026-10-08

use super::{diagnostics, Published};
use std::io::{Read, Write};
use std::path::{Component, Path, PathBuf};
use std::process::ExitCode;
use typst_core::compiler::eval::pdf_standards_conflict_diagnostic;
use typst_core::contracts::world::World;
use typst_core::entities::document_format_options::{
    PdfAccessibility, PdfArchival, PdfStandard, PdfStandards,
};
use typst_core::entities::source_result::SourceDiagnostic;
use typst_core::entities::source_result::{Message, MessageArg, MessageKey};
use typst_core::entities::world_types::{FileError, FileResult};
use typst_infra::pipeline::{
    compile_to_bundle_files,
    compile_to_pdf_bytes_full_error_and_document_id_with_features_and_tagged_and_pretty_and_pages_and_standard_override,
    compile_to_pdf_bytes_with_timings_full_error_and_document_id_with_features_and_tagged_and_pretty_and_pages_and_standard_override,
    compile_to_png_output_files, compile_to_svg_output_files, BundleCompileOptions,
    BundleFile,
};
use typst_infra::world::SystemWorld;
use typst_shell::cli::{CompileIntent, OutputFormat};

/// `failed to acquire compilation metadata: <reason>` for a file error.
pub(super) fn metadata_error(error: &FileError) -> Message {
    Message::new(
        MessageKey::FailedToAcquireMetadata,
        vec![diagnostics::file_error(error)],
    )
}

fn report_in_order(
    status: impl FnOnce() -> std::io::Result<()>,
    diagnostics: impl FnOnce() -> std::io::Result<()>,
) -> std::io::Result<()> {
    status()?;
    diagnostics()
}

fn write_stdout_to(out: &mut impl Write, bytes: &[u8]) -> std::io::Result<()> {
    out.write_all(bytes)?;
    out.flush()
}

fn write_bundle_output(destination: &Path, files: &[BundleFile]) -> std::io::Result<()> {
    std::fs::create_dir_all(destination)?;
    let root = std::fs::canonicalize(destination)?;
    for file in files {
        let relative = Path::new(&file.path);
        if !relative
            .components()
            .all(|component| matches!(component, Component::Normal(_)))
        {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "invalid bundle file path",
            ));
        }
        let path = destination.join(relative);
        let parent = path.parent().ok_or_else(|| {
            std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "invalid bundle file parent",
            )
        })?;
        std::fs::create_dir_all(parent)?;
        if !std::fs::canonicalize(parent)?.starts_with(&root)
            || std::fs::symlink_metadata(&path)
                .is_ok_and(|metadata| metadata.file_type().is_symlink())
        {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "bundle file would escape output directory",
            ));
        }
        std::fs::write(path, &file.data)?;
    }
    Ok(())
}

fn after_metadata<T>(
    dependencies: &FileResult<Vec<PathBuf>>,
    diagnostic_errors: &[FileError],
    publish: impl FnOnce() -> T,
) -> Result<T, Vec<FileError>> {
    let mut errors = Vec::new();
    if let Err(error) = dependencies {
        errors.push(error.clone());
    }
    errors.extend_from_slice(diagnostic_errors);
    if errors.is_empty() {
        Ok(publish())
    } else {
        Err(errors)
    }
}

pub(super) fn run_compile(intent: CompileIntent) -> std::io::Result<ExitCode> {
    let mut report_status = |_, _| Ok(());
    run_compile_observed(intent, &mut report_status).map(|outcome| outcome.0)
}

pub(super) fn run_compile_observed(
    intent: CompileIntent,
    report_status: &mut impl FnMut(ExitCode, bool) -> std::io::Result<()>,
) -> std::io::Result<(ExitCode, FileResult<Vec<PathBuf>>, Option<Published>)> {
    let mut written_outputs = Vec::new();
    run_compile_observed_with_sessions(
        intent,
        report_status,
        None,
        None,
        None,
        &mut written_outputs,
    )
}

pub(super) fn run_compile_observed_with_sessions(
    intent: CompileIntent,
    report_status: &mut impl FnMut(ExitCode, bool) -> std::io::Result<()>,
    font_session: Option<std::sync::Arc<typst_infra::world::FontCatalogSession>>,
    source_session: Option<std::sync::Arc<typst_infra::world::SourceSession>>,
    compile_session: Option<&typst_infra::pipeline::PdfCompileSession>,
    written_outputs: &mut Vec<PathBuf>,
) -> std::io::Result<(ExitCode, FileResult<Vec<PathBuf>>, Option<Published>)> {
    // P428 (DEBT-59): `full_error` é fiado de RunIntent até L1 pelo caminho
    // interno de L3. O campo mantém default `false` quando a flag não é usada.
    let CompileIntent {
        locale,
        features,
        input,
        output,
        output_format,
        html_serialization,
        root,
        font_paths,
        colored,
        full_error,
        timings_json,
        document_id,
        inputs,
        compact,
        pretty,
        ppi,
        pdf_tagged,
        no_pdf_tags,
        oracle_pdf,
        cert_path,
        pages,
        pdf_standard,
        diagnostic_format,
        include_system_fonts,
        include_embedded_fonts,
        creation_timestamp,
        deps,
        make_deps_deprecated,
    } = intent;
    let short = diagnostic_format == typst_shell::cli::DiagnosticFormat::Short;
    // The creation date reaches the PDF writer through `SOURCE_DATE_EPOCH`,
    // which `--creation-timestamp` stands for in the language's CLI.
    if let Some(timestamp) = creation_timestamp {
        std::env::set_var("SOURCE_DATE_EPOCH", timestamp.to_string());
    }
    // ref: lab/typst-original/crates/typst-cli/src/compile.rs:155-180
    let mut cli_warnings = Vec::new();
    if make_deps_deprecated {
        cli_warnings.push(SourceDiagnostic::warning(
            typst_core::entities::span::Span::detached(),
            Message::plain(MessageKey::MakeDepsDeprecated),
        ));
    }
    let pages_imply_untagged = output_format == OutputFormat::Pdf
        && pages.is_some()
        && pdf_tagged.is_none()
        && !no_pdf_tags;
    if pages_imply_untagged {
        cli_warnings.push(
            SourceDiagnostic::warning(
                typst_core::entities::span::Span::detached(),
                Message::plain(MessageKey::PagesImplyUntagged),
            )
            .with_hint(Message::plain(MessageKey::ResultingPdfInaccessible))
            .with_hint(Message::plain(MessageKey::AddPdfTaggedFalseToSilence)),
        );
    }

    if output_format == OutputFormat::Bundle {
        if output == Path::new("-") {
            diagnostics::write_error(
                locale,
                &Message::plain(MessageKey::CannotWriteBundleToStdout),
                &[],
            )?;
            return Ok((ExitCode::from(2), Ok(vec![input]), None));
        }
        if !features.contains(typst_core::entities::compiler_features::Feature::Bundle) {
            diagnostics::write_error(
                locale,
                &Message::plain(MessageKey::BundleExportRequiresFeatureFlag),
                &[Message::plain(MessageKey::BundleExportExperimental)],
            )?;
            return Ok((ExitCode::from(1), Ok(vec![input]), None));
        }
    }

    // **P1468** — gate CLI-only do braço PDF: `--pages` + `--pdf-tagged=true`
    // explícito é erro antes de compilar (não envolve `PagedDocument` nem
    // pipeline — checagem puramente entre duas flags já parseadas,
    // `wiring.md` P1468). Verificado aqui, antes de `SystemWorld`/`Source`
    // (construídos mais abaixo para todos os formatos), para não tentar I/O
    // de compilação — mesmo comportamento medido no vanilla
    // (`typst-cli/src/compile.rs:162-165`). Neutro para PNG/SVG/HTML.
    // Distinta do erro documental de `infra/pipeline.md` P1468, que só
    // dispara quando é o documento a pedir `tagged: true`.
    if matches!(output_format, OutputFormat::Pdf)
        && pages.is_some()
        && pdf_tagged == Some(true)
    {
        report_in_order(
            || report_status(ExitCode::from(1), false),
            || {
                diagnostics::write_error(
                    locale,
                    &Message::plain(MessageKey::CannotEnablePdfTagsWithPageRange),
                    &[],
                )
            },
        )?;
        return Ok((ExitCode::from(1), Ok(vec![input]), None));
    }

    // **P1469** (escopo reduzido — contrato de linguagem) — gate CLI-only
    // do braço PDF: `--pdf-standard` com um dos quatro perfis acessíveis
    // (`a-1a`/`a-2a`/`a-3a`/`ua-1`) combinado com `tagged` resolvido
    // `false` só pela CLI (explícito, legado `--no-pdf-tags`, ou colapsado
    // por `--pages` sem decisão explícita) é erro antes de compilar
    // (`wiring.md` P1469, análogo ao gate `pages`+`tagged` de P1468).
    // Distinta da checagem documental completa de `infra/pipeline.md`
    // P1469, que só dispara depois de CLI+documento combinados.
    let standard_override = if matches!(output_format, OutputFormat::Pdf) {
        let tagged_resolved_cli_only: Option<bool> = match pdf_tagged {
            Some(explicit) => Some(explicit),
            None if no_pdf_tags => Some(false),
            None if pages.is_some() => Some(false),
            None => None,
        };

        if tagged_resolved_cli_only == Some(false) {
            #[expect(
                clippy::type_complexity,
                reason = "ACCESSIBLE: composição estática de standards e labels existentes"
            )]
            const ACCESSIBLE: [(PdfStandard, fn() -> &'static str); 4] = [
                (PdfStandard::A1a, || PdfArchival::A1a.label()),
                (PdfStandard::A2a, || PdfArchival::A2a.label()),
                (PdfStandard::A3a, || PdfArchival::A3a.label()),
                (PdfStandard::Ua1, || PdfAccessibility::Ua1.label()),
            ];
            let accessible_name = ACCESSIBLE.iter().find_map(|(standard, label)| {
                pdf_standard.contains(standard).then(label)
            });
            if let Some(name) = accessible_name {
                // Hint só quando a causa raiz do `false` foi o colapso por
                // `--pages` (sem decisão explícita de `--pdf-tagged`/
                // `--no-pdf-tags`) — mesma regra medida em `shell/cli.md`
                // P1469.
                let with_hint = !no_pdf_tags && pages.is_some();
                report_in_order(
                    || report_status(ExitCode::from(1), false),
                    || {
                        let message = Message::new(
                            MessageKey::CannotDisablePdfTagsForStandard,
                            vec![MessageArg::Text(name.to_string())],
                        );
                        if with_hint {
                            diagnostics::write_error(
                                locale,
                                &message,
                                &[Message::plain(MessageKey::PagesImplyPdfTaggedFalse)],
                            )?;
                        } else {
                            diagnostics::write_error(locale, &message, &[])?;
                        }

                        Ok(())
                    },
                )?;
                return Ok((ExitCode::from(1), Ok(vec![input]), None));
            }
        }

        // Gate não disparou — validar conflitos entre os nomes da própria
        // lista `--pdf-standard` (mesma função de `compiler/eval/rules.rs`
        // P1469, reaproveitada para o caso CLI). Lista vazia produz `None`
        // (delega ao documento/default).
        if pdf_standard.is_empty() {
            None
        } else {
            match PdfStandards::new(pdf_standard.iter().copied()) {
                Ok(resolved) => Some(resolved),
                Err(conflict) => {
                    let diag = pdf_standards_conflict_diagnostic(conflict);
                    report_in_order(
                        || report_status(ExitCode::from(1), false),
                        || {
                            diagnostics::write_error(locale, &diag.message, &diag.hints)?;

                            Ok(())
                        },
                    )?;
                    return Ok((ExitCode::from(1), Ok(vec![input]), None));
                }
            }
        }
    } else {
        None
    };

    let from_stdin = input == Path::new("-");
    let world = if from_stdin {
        let stdin_root = match root.canonicalize() {
            Ok(root) => root,
            Err(error) => {
                report_in_order(
                    || report_status(ExitCode::from(1), false),
                    || {
                        if error.kind() == std::io::ErrorKind::NotFound {
                            diagnostics::write_error(
                                locale,
                                &Message::new(
                                    MessageKey::RootDirectoryNotFound,
                                    vec![MessageArg::Text(root.display().to_string())],
                                ),
                                &[],
                            )?;
                        } else {
                            diagnostics::write_error(
                                locale,
                                &Message::external(error.to_string()),
                                &[],
                            )?;
                        }

                        Ok(())
                    },
                )?;
                return Ok((ExitCode::from(1), Ok(vec![]), None));
            }
        };
        let mut bytes = Vec::new();
        if let Err(error) = std::io::stdin().lock().read_to_end(&mut bytes) {
            if error.kind() != std::io::ErrorKind::BrokenPipe {
                report_in_order(
                    || report_status(ExitCode::from(2), false),
                    || {
                        diagnostics::write_error(
                            locale,
                            &Message::new(
                                MessageKey::FailedToReadStdin,
                                vec![diagnostics::os_error(&error)],
                            ),
                            &[],
                        )
                    },
                )?;
                return Ok((ExitCode::from(2), Ok(vec![]), None));
            }
        }
        let text = match String::from_utf8(bytes) {
            Ok(text) => text,
            Err(_) => {
                report_in_order(
                    || report_status(ExitCode::from(1), false),
                    || {
                        diagnostics::write_error(
                            locale,
                            &Message::plain(MessageKey::FileInvalidUtf8),
                            &[Message::plain(MessageKey::FileWithoutExtensionHint)],
                        )?;
                        diagnostics::write_stderr("\n")?;

                        Ok(())
                    },
                )?;
                return Ok((ExitCode::from(1), Ok(vec![]), None));
            }
        };
        SystemWorld::for_stdin(stdin_root, text)
    } else {
        // The world receives the input's own path, so an explicit root keeps
        // the input's place inside it.
        let main_path = match input.file_name() {
            Some(_) if input.is_absolute() => input.clone(),
            Some(_) => std::env::current_dir()
                .map(|cwd| cwd.join(&input))
                .unwrap_or_else(|_| input.clone()),
            None => {
                report_in_order(
                    || report_status(ExitCode::from(2), false),
                    || {
                        diagnostics::write_error(
                            locale,
                            &Message::new(
                                MessageKey::InputPathNeedsFileName,
                                vec![MessageArg::Text(input.display().to_string())],
                            ),
                            &[],
                        )?;

                        Ok(())
                    },
                )?;
                return Ok((ExitCode::from(2), Ok(vec![input]), None));
            }
        };
        let created = match source_session {
            Some(session) => {
                SystemWorld::new_with_source_session(&root, &main_path, session)
            }
            None => SystemWorld::new(&root, &main_path),
        };
        match created {
            Ok(world) => world,
            Err(error) => {
                // ref: lab/typst-original/crates/typst-cli/src/world.rs
                let (code, message) = match &error {
                    typst_infra::world::SystemWorldError::MainNotFound(_) => (
                        1,
                        Message::new(
                            MessageKey::InputFileNotFound,
                            vec![MessageArg::Text(input.display().to_string())],
                        ),
                    ),
                    typst_infra::world::SystemWorldError::RootNotFound(_)
                    | typst_infra::world::SystemWorldError::OutsideRoot => {
                        (1, error.message())
                    }
                    typst_infra::world::SystemWorldError::Io(_) => (2, error.message()),
                };
                report_in_order(
                    || report_status(ExitCode::from(code), false),
                    || diagnostics::write_error(locale, &message, &[]),
                )?;
                return Ok((ExitCode::from(code), Ok(vec![input]), None));
            }
        }
    };
    let all_fonts = include_system_fonts && include_embedded_fonts;
    let world = if !all_fonts {
        world.with_font_selection(
            &font_paths,
            include_system_fonts,
            include_embedded_fonts,
        )
    } else if let Some(session) = font_session {
        world.with_font_catalog_session(session, &font_paths)
    } else {
        world.with_fonts_and_system(&font_paths)
    }
    .with_inputs(inputs)
    .with_custom_ca(cert_path)
    .with_plugin_host(std::sync::Arc::new(
        typst_infra::plugin_host::WasmiPluginHost::new(),
    ));

    let source = match world.source(world.main()) {
        Ok(s) => s,
        Err(e) => {
            report_in_order(
                || report_status(ExitCode::from(2), false),
                || diagnostics::write_error(locale, &e.message(), &[]),
            )?;
            let dependencies = world.dependencies();
            if let Err(error) = &dependencies {
                diagnostics::write_error(locale, &metadata_error(error), &[])?;
            }
            return Ok((ExitCode::from(2), dependencies, None));
        }
    };

    // P870 — dispatch por formato de saída: PDF, PNG (primeira página) ou SVG.
    // **P956** — a flag `--compact` (bool cru de L2) é traduzida aqui para
    // `StreamMode` (L3) e passada apenas às chamadas PDF; PNG/SVG não têm
    // content stream PDF e não recebem modo.
    let stream_mode = if compact {
        typst_infra::export::StreamMode::Compact
    } else {
        typst_infra::export::StreamMode::Verbose
    };
    let pretty_override = pretty;
    // **P1467** — preserva a ausência de decisão CLI (`None`) até a pipeline
    // consultar `#set format.pdf(tagged: ...)` no documento (Núcleo
    // `format-option-precedence`); só colapsa a precedência **entre as duas
    // flags de CLI** (`--pdf-tagged` vence o legado `--no-pdf-tags`).
    let untagged = no_pdf_tags || pages_imply_untagged;
    let pdf_tagged_override: Option<bool> = match pdf_tagged {
        Some(explicit) => Some(explicit),
        None if untagged => Some(false),
        None => None,
    };
    // **P980** — a flag `--oracle-pdf` (bool cru de L2) selecciona a
    // entrada do oráculo de paridade de operador (só afecta PDF).
    let oracle_pdf = oracle_pdf && matches!(output_format, OutputFormat::Pdf);
    let emit_html_experimental_warning = matches!(&output_format, OutputFormat::Html)
        && features.contains(typst_core::entities::compiler_features::Feature::Html);
    let mut bundle_files: Option<Vec<BundleFile>> = None;
    // Page collections of SVG and PNG output.
    let mut svg_outputs: Option<Vec<(PathBuf, Vec<u8>)>> = None;
    let mut published: Option<Published> = None;
    let (result, warnings, timings): (
        Result<Vec<u8>, Vec<SourceDiagnostic>>,
        Vec<SourceDiagnostic>,
        typst_infra::pipeline::Timings,
    ) = match output_format {
        OutputFormat::Bundle => {
            let html_mode = match html_serialization {
                typst_shell::cli::HtmlSerialization::Crystalline => {
                    typst_infra::export::HtmlSerializationMode::Crystalline
                }
                typst_shell::cli::HtmlSerialization::Vanilla => {
                    typst_infra::export::HtmlSerializationMode::Vanilla
                }
            };
            let (result, warnings, timings) = compile_to_bundle_files(
                &world,
                &source,
                BundleCompileOptions {
                    full_error,
                    features,
                    document_id,
                    pdf_stream_mode: stream_mode,
                    pdf_serialization: typst_infra::export::PdfSerializationMode::Compact,
                    pdf_tagged_override,
                    pdf_pages_override: pages.clone(),
                    pdf_standard_override: standard_override,
                    png_ppi_override: ppi,
                    html_serialization: html_mode,
                    pretty_override,
                },
            );
            match result {
                Ok(files) => {
                    bundle_files = Some(files);
                    (Ok(Vec::new()), warnings, timings)
                }
                Err(errors) => (Err(errors), warnings, timings),
            }
        }
        OutputFormat::Pdf => {
            if oracle_pdf {
                let (r, w) =
                    typst_infra::pipeline::compile_to_pdf_bytes_oracle_with_features_and_tagged_and_pretty_and_pages_and_standard_override(
                        &world,
                        &source,
                        full_error,
                        document_id,
                        stream_mode,
                        pdf_tagged_override,
                        features,
                        pretty_override,
                        pages.clone(),
                        standard_override,
                    );
                (r, w, typst_infra::pipeline::Timings::default())
            } else if let Some(session) = compile_session {
                typst_infra::pipeline::compile_pdf_in_session(
                    &world,
                    &source,
                    typst_infra::pipeline::PdfSessionOptions {
                        full_error,
                        document_id,
                        stream_mode,
                        pdf_tagged_override,
                        features,
                        pretty_override,
                        pages_override: pages.clone(),
                        standard_override,
                    },
                    session,
                )
            } else if timings_json.is_some() {
                let (r, w, t) =
                    compile_to_pdf_bytes_with_timings_full_error_and_document_id_with_features_and_tagged_and_pretty_and_pages_and_standard_override(
                        &world,
                        &source,
                        full_error,
                        document_id,
                        stream_mode,
                        pdf_tagged_override,
                        features,
                        pretty_override,
                        pages.clone(),
                        standard_override,
                    );
                (r, w, t)
            } else {
                let (r, w) =
                    compile_to_pdf_bytes_full_error_and_document_id_with_features_and_tagged_and_pretty_and_pages_and_standard_override(
                        &world,
                        &source,
                        full_error,
                        document_id,
                        stream_mode,
                        pdf_tagged_override,
                        features,
                        pretty_override,
                        pages.clone(),
                        standard_override,
                    );
                (r, w, typst_infra::pipeline::Timings::default())
            }
        }
        OutputFormat::Png => {
            let (result, warnings, measured_timings) = compile_to_png_output_files(
                &world,
                &source,
                full_error,
                features,
                ppi,
                pages.clone(),
                &output,
            );
            let result = result.map(|files| {
                svg_outputs = Some(files);
                Vec::new()
            });
            let timings = if timings_json.is_some() {
                measured_timings
            } else {
                typst_infra::pipeline::Timings::default()
            };
            (result, warnings, timings)
        }
        OutputFormat::Svg => {
            let (result, warnings, measured_timings) = compile_to_svg_output_files(
                &world,
                &source,
                full_error,
                features,
                pretty_override,
                pages.clone(),
                &output,
            );
            let result = result.map(|files| {
                svg_outputs = Some(files);
                Vec::new()
            });
            let timings = if timings_json.is_some() {
                measured_timings
            } else {
                typst_infra::pipeline::Timings::default()
            };
            (result, warnings, timings)
        }
        OutputFormat::Html => {
            let html_serialization = match html_serialization {
                typst_shell::cli::HtmlSerialization::Crystalline => {
                    typst_infra::export::HtmlSerializationMode::Crystalline
                }
                typst_shell::cli::HtmlSerialization::Vanilla => {
                    typst_infra::export::HtmlSerializationMode::Vanilla
                }
            };
            let (r, w) =
                typst_infra::pipeline::compile_to_html_string_with_features_and_serialization_and_pretty_override(
                    &world,
                    &source,
                    features,
                    html_serialization,
                    pretty_override,
                );
            (r.map(String::into_bytes), w, typst_infra::pipeline::Timings::default())
        }
    };
    let dependencies = world.dependencies();
    let (error_text, mut diagnostic_errors) = match &result {
        Err(errors) => {
            diagnostics::prepare(&world, errors, &input, colored, short, locale)
        }
        Ok(_) => (String::new(), Vec::new()),
    };
    let warnings: Vec<_> = cli_warnings.into_iter().chain(warnings).collect();
    let has_warnings = !warnings.is_empty();
    let (warning_text, warning_errors) =
        diagnostics::prepare(&world, &warnings, &input, colored, short, locale);
    diagnostic_errors.extend(warning_errors);
    let mut operational_error = None;

    let exit_code =
        match after_metadata(&dependencies, &diagnostic_errors, || match result {
            Ok(output_bytes) => {
                let write_result = if let Some(files) = bundle_files.as_ref() {
                    written_outputs.push(output.clone());
                    write_bundle_output(&output, files)
                } else if let Some(files) = svg_outputs.as_ref() {
                    files.iter().try_for_each(|(path, bytes)| {
                        if path == Path::new("-") {
                            write_stdout_to(&mut std::io::stdout().lock(), bytes)
                        } else {
                            written_outputs.push(path.clone());
                            std::fs::write(path, bytes)
                        }
                    })
                } else if output == Path::new("-") {
                    write_stdout_to(&mut std::io::stdout().lock(), &output_bytes)
                } else {
                    written_outputs.push(output.clone());
                    std::fs::write(&output, &output_bytes)
                };
                if let Err(e) = write_result {
                    operational_error = Some(diagnostics::error_report(
                        locale,
                        &Message::new(
                            MessageKey::FailedToWriteOutput,
                            vec![
                                MessageArg::Text(output.display().to_string()),
                                diagnostics::os_error(&e),
                            ],
                        ),
                        &[],
                    ));
                } else if let Some(path) = timings_json.as_ref() {
                    if let Err(e) = std::fs::write(path, timings.to_json()) {
                        operational_error = Some(diagnostics::error_report(
                            locale,
                            &Message::new(
                                MessageKey::FailedToWriteTimings,
                                vec![
                                    MessageArg::Text(path.display().to_string()),
                                    diagnostics::os_error(&e),
                                ],
                            ),
                            &[],
                        ));
                    }
                }
                if operational_error.is_some() {
                    ExitCode::from(2)
                } else {
                    if let Some(files) = bundle_files.take() {
                        published = Some(Published::Bundle(files));
                    } else if output_format == OutputFormat::Html {
                        published = Some(Published::Html(
                            String::from_utf8_lossy(&output_bytes).into_owned(),
                        ));
                    }
                    ExitCode::SUCCESS
                }
            }
            Err(_) => {
                if let Some(path) = timings_json.as_ref() {
                    if let Err(e) = std::fs::write(path, timings.to_json()) {
                        operational_error = Some(diagnostics::error_report(
                            locale,
                            &Message::new(
                                MessageKey::FailedToWriteTimings,
                                vec![
                                    MessageArg::Text(path.display().to_string()),
                                    diagnostics::os_error(&e),
                                ],
                            ),
                            &[],
                        ));
                    }
                }
                if operational_error.is_some() {
                    ExitCode::from(2)
                } else {
                    ExitCode::from(1)
                }
            }
        }) {
            Ok(exit_code) => exit_code,
            Err(errors) => {
                operational_error = Some(
                    errors
                        .iter()
                        .map(|error| {
                            diagnostics::error_report(locale, &metadata_error(error), &[])
                        })
                        .collect::<String>(),
                );
                ExitCode::from(2)
            }
        };

    report_in_order(
        || report_status(exit_code, has_warnings),
        || {
            diagnostics::write_stderr(&error_text)?;
            if emit_html_experimental_warning {
                diagnostics::write_stderr(&diagnostics::html_experimental_warning(
                    locale,
                ))?;
            }
            if output_format == OutputFormat::Bundle {
                diagnostics::write_stderr(&diagnostics::bundle_experimental_warning(
                    locale,
                ))?;
            }
            diagnostics::write_stderr(&warning_text)?;
            if let Some(error) = operational_error {
                diagnostics::write_stderr(&error)?;
            }

            Ok(())
        },
    )?;

    // P204G (M8): logging opt-in. `CRYSTALLINE_MEASUREMENTS=1`
    // dump cache_stats + introspector_call_counts no fim do
    // pipeline. Default silencioso. Não muda valores em tests
    // (env var não setada por defeito).
    if std::env::var("CRYSTALLINE_MEASUREMENTS").as_deref() == Ok("1") {
        let stats = typst_infra::measurements::cache_stats();
        let counts = typst_infra::measurements::introspector_call_counts();
        diagnostics::write_stderr(&format!(
            "[crystalline] cache_stats: evict_calls={} last_max_age={}\n",
            stats.evict_calls, stats.last_max_age,
        ))?;
        diagnostics::write_stderr(&format!(
            "[crystalline] introspector_call_counts: total={}\n",
            counts.total,
        ))?;
        for (method, count) in &counts.per_method {
            if *count > 0 {
                diagnostics::write_stderr(&format!(
                    "[crystalline]   {}: {}\n",
                    method, count
                ))?;
            }
        }
    }

    if let (Some((path, format)), Ok(inputs)) = (&deps, &dependencies) {
        let outputs =
            (exit_code == ExitCode::SUCCESS).then_some(written_outputs.as_slice());
        if let Err(error) = write_deps(path, *format, &root, inputs, outputs) {
            diagnostics::write_error(
                locale,
                &Message::new(
                    MessageKey::FailedToWriteDependencies,
                    vec![
                        MessageArg::Text(path.display().to_string()),
                        diagnostics::os_error(&error),
                    ],
                ),
                &[],
            )?;
        }
    }

    Ok((exit_code, dependencies, published))
}

/// ref: lab/typst-original/crates/typst-cli/src/deps.rs
/// Writes the compilation's dependencies in the language's three formats.
/// Inputs are relative to the current directory through the root; `outputs`
/// is `None` when the compilation failed.
pub(super) fn write_deps(
    destination: &Path,
    format: typst_shell::cli::DepsFormat,
    root: &Path,
    dependencies: &[PathBuf],
    outputs: Option<&[PathBuf]>,
) -> std::io::Result<()> {
    use std::io::Write;
    use typst_shell::cli::DepsFormat;
    let current = std::env::current_dir()?;
    let absolute_root =
        if root.is_absolute() { root.to_path_buf() } else { current.join(root) };
    let relative_root = pathdiff::diff_paths(&absolute_root, &current)
        .unwrap_or_else(|| absolute_root.clone());
    let inputs: Vec<PathBuf> = dependencies
        .iter()
        .map(|dependency| {
            dependency
                .strip_prefix(&absolute_root)
                .map_or_else(|_| dependency.clone(), |rest| relative_root.join(rest))
        })
        .collect();
    let mut bytes = Vec::new();
    match format {
        DepsFormat::Json => {
            let text = |path: &Path| {
                path.to_str().map(str::to_owned).ok_or_else(|| {
                    std::io::Error::new(
                        std::io::ErrorKind::InvalidData,
                        format!("{path:?} is not valid UTF-8"),
                    )
                })
            };
            let inputs =
                inputs.iter().map(|p| text(p)).collect::<std::io::Result<Vec<_>>>()?;
            let outputs = outputs
                .map(|outputs| {
                    outputs.iter().map(|p| text(p)).collect::<std::io::Result<Vec<_>>>()
                })
                .transpose()?;
            let list = |items: &[String]| {
                let items: Vec<_> = items.iter().map(|item| json_string(item)).collect();
                format!("[{}]", items.join(","))
            };
            let outputs = outputs.as_deref().map_or_else(|| "null".to_owned(), list);
            let json = format!("{{\"inputs\":{},\"outputs\":{outputs}}}", list(&inputs));
            bytes.extend_from_slice(json.as_bytes());
        }
        DepsFormat::Zero => {
            for input in &inputs {
                bytes.extend_from_slice(input.as_os_str().as_encoded_bytes());
                bytes.push(0);
            }
        }
        DepsFormat::Make => {
            let Some(outputs) = outputs else { return Ok(()) };
            let targets: Vec<_> =
                outputs.iter().filter_map(|p| p.to_str()).map(munge).collect();
            bytes.extend_from_slice(targets.join(" ").as_bytes());
            bytes.push(b':');
            for input in inputs.iter().filter_map(|p| p.to_str()) {
                bytes.push(b' ');
                bytes.extend_from_slice(munge(input).as_bytes());
            }
            bytes.push(b'\n');
        }
    }
    if destination == Path::new("-") {
        let stdout = std::io::stdout();
        let mut out = stdout.lock();
        out.write_all(&bytes)?;
        out.flush()
    } else {
        std::fs::write(destination, bytes)
    }
}

/// A JSON string literal, escaped as `serde_json` does.
fn json_string(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for c in value.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0c}' => out.push_str("\\f"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// GCC-style escaping of a make dependency path (vanilla `deps.rs::munge`).
fn munge(s: &str) -> String {
    let mut res = String::with_capacity(s.len());
    let mut slashes = 0;
    for c in s.chars() {
        match c {
            '\\' => slashes += 1,
            '$' => {
                res.push('$');
                slashes = 0;
            }
            ':' | '#' => {
                res.push('\\');
                slashes = 0;
            }
            ' ' | '\t' => {
                for _ in 0..=slashes {
                    res.push('\\');
                }
                slashes = 0;
            }
            _ => slashes = 0,
        }
        res.push(c);
    }
    res
}

#[cfg(test)]
mod tests {
    // Testes históricos P1323/P1366, conservados na atomização do wiring.
    #[test]
    fn p1323_html_experimental_warning_matches_ratified_envelope() {
        let expected = concat!(
            "warning: html export is under active development and incomplete\n",
            " = hint: its behaviour may change at any time\n",
            " = hint: do not rely on this feature for production use cases\n",
            " = hint: see https://github.com/typst/typst/issues/5512 for more information\n",
            "\n",
        );
        assert_eq!(
            super::diagnostics::html_experimental_warning(
                typst_shell::catalog::Locale::En
            )
            .as_bytes(),
            expected.as_bytes()
        );
    }

    #[test]
    fn p1366_report_in_order_runs_status_before_diagnostics_once() {
        use std::cell::{Cell, RefCell};

        let order = RefCell::new(Vec::new());
        let status_calls = Cell::new(0);
        let diagnostics_calls = Cell::new(0);

        super::report_in_order(
            || {
                order.borrow_mut().push("status");
                status_calls.set(status_calls.get() + 1);
                Ok(())
            },
            || {
                order.borrow_mut().push("diagnostics");
                diagnostics_calls.set(diagnostics_calls.get() + 1);
                Ok(())
            },
        )
        .expect("healthy status and diagnostic fixture");

        assert_eq!(&*order.borrow(), &["status", "diagnostics"]);
        assert_eq!(status_calls.get(), 1);
        assert_eq!(diagnostics_calls.get(), 1);
    }
}

#[cfg(test)]
mod metadata_tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    #[test]
    fn metadata_failure_blocks_real_publication_and_preserves_prior_bytes() {
        let path = std::env::temp_dir()
            .join(format!("tekt-metadata-publication-{}", std::process::id()));
        std::fs::write(&path, b"previous valid artifact").expect("destination fixture");
        let called = Cell::new(false);
        let dependency_error = FileError::Other(None);
        let source_error = FileError::Other(None);
        for (deps, errors, expected) in [
            (Err(dependency_error.clone()), vec![], vec![dependency_error.clone()]),
            (Ok(vec![]), vec![source_error.clone()], vec![source_error.clone()]),
            (
                Err(dependency_error.clone()),
                vec![source_error.clone()],
                vec![dependency_error, source_error],
            ),
        ] {
            let outcome = after_metadata(&deps, &errors, || {
                called.set(true);
                std::fs::write(&path, b"must not be published")
            });
            assert_eq!(outcome.unwrap_err(), expected);
            assert!(!called.get());
            assert_eq!(std::fs::read(&path).unwrap(), b"previous valid artifact");
        }
        let outcome = after_metadata(&Ok(vec![]), &[], || {
            std::fs::write(&path, b"new healthy artifact")
        });
        assert!(matches!(outcome, Ok(Ok(()))));
        assert_eq!(std::fs::read(&path).unwrap(), b"new healthy artifact");
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn metadata_status_precedes_retained_diagnostics_and_operational_errors() {
        let order = RefCell::new(Vec::new());
        let status_calls = Cell::new(0);
        let outcome: Result<(), Vec<FileError>> =
            after_metadata(&Err(FileError::Other(None)), &[], || {
                panic!("must not publish")
            });
        assert_eq!(outcome, Err(vec![FileError::Other(None)]));
        report_in_order(
            || {
                status_calls.set(status_calls.get() + 1);
                order.borrow_mut().push("status2");
                Ok(())
            },
            || {
                order.borrow_mut().extend([
                    "original error",
                    "original warning",
                    "operational error",
                ]);
                Ok(())
            },
        )
        .expect("healthy status and diagnostic fixture");
        assert_eq!(status_calls.get(), 1);
        assert_eq!(
            *order.borrow(),
            ["status2", "original error", "original warning", "operational error"]
        );
    }
}

#[cfg(test)]
mod stderr_order_tests {
    use super::*;
    use std::cell::Cell;
    #[test]
    fn stderr_failed_status_stops_diagnostics_without_retry() {
        let status_calls = Cell::new(0);
        let diagnostic_calls = Cell::new(0);
        let error = report_in_order(
            || {
                status_calls.set(status_calls.get() + 1);
                Err(std::io::Error::from_raw_os_error(28))
            },
            || {
                diagnostic_calls.set(diagnostic_calls.get() + 1);
                Ok(())
            },
        )
        .expect_err("status write must fail");
        assert_eq!(error.raw_os_error(), Some(28));
        assert_eq!((status_calls.get(), diagnostic_calls.get()), (1, 0));
    }
    #[test]
    fn stderr_failed_diagnostics_preserves_error_after_single_status() {
        let status_calls = Cell::new(0);
        let diagnostic_calls = Cell::new(0);
        let error = report_in_order(
            || {
                status_calls.set(status_calls.get() + 1);
                Ok(())
            },
            || {
                diagnostic_calls.set(diagnostic_calls.get() + 1);
                Err(std::io::Error::from_raw_os_error(32))
            },
        )
        .expect_err("diagnostic flush must fail");
        assert_eq!(error.raw_os_error(), Some(32));
        assert_eq!((status_calls.get(), diagnostic_calls.get()), (1, 1));
    }
}

#[cfg(test)]
mod document_stdout_tests {
    use super::write_stdout_to;
    use std::io::{self, Write};

    #[derive(Default)]
    struct Sink {
        bytes: Vec<u8>,
        fail_write: bool,
        fail_flush: bool,
        flushes: usize,
    }

    impl Write for Sink {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            if self.fail_write {
                return Err(io::Error::from_raw_os_error(32));
            }
            let n = bytes.len().min(2);
            self.bytes.extend_from_slice(&bytes[..n]);
            Ok(n)
        }

        fn flush(&mut self) -> io::Result<()> {
            self.flushes += 1;
            if self.fail_flush {
                Err(io::Error::from_raw_os_error(28))
            } else {
                Ok(())
            }
        }
    }

    #[test]
    fn document_stdout_short_writes_complete_and_flush_once() {
        let mut out = Sink::default();
        let bytes = b"<!DOCTYPE html><p>Unicode: \xCE\xB1</p>";
        write_stdout_to(&mut out, bytes).unwrap();
        assert_eq!(out.bytes, bytes);
        assert_eq!(out.flushes, 1);
    }

    #[test]
    fn document_stdout_write_error_preserves_cause_without_flush() {
        let mut out = Sink { fail_write: true, ..Sink::default() };
        assert_eq!(
            write_stdout_to(&mut out, b"html").unwrap_err().raw_os_error(),
            Some(32)
        );
        assert!(out.bytes.is_empty());
        assert_eq!(out.flushes, 0);
    }

    #[test]
    fn document_stdout_flush_only_error_is_not_success() {
        let mut out = Sink { fail_flush: true, ..Sink::default() };
        assert_eq!(
            write_stdout_to(&mut out, b"html").unwrap_err().raw_os_error(),
            Some(28)
        );
        assert_eq!(out.bytes, b"html");
        assert_eq!(out.flushes, 1);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn document_stdout_buffered_full_device_is_not_success() {
        let file = std::fs::OpenOptions::new().write(true).open("/dev/full").unwrap();
        let mut out = io::BufWriter::with_capacity(4096, file);
        assert_eq!(
            write_stdout_to(&mut out, b"<p>short HTML</p>")
                .unwrap_err()
                .raw_os_error(),
            Some(28)
        );
        // Do not let BufWriter's Drop retry the failed flush.
        let (_, pending) = out.into_parts();
        assert_eq!(pending.unwrap(), b"<p>short HTML</p>");
    }
}

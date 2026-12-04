//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/shell/cli/resolve.md
//! @prompt-hash ed568080
//! @layer L2
//! @updated 2026-12-03
//!
//! Pure resolution of output, format, root and colour (ADR-0109 atomization of `shell/cli.md`).

use std::io::IsTerminal;
use std::path::{Path, PathBuf};

use super::args::{ColorWhen, OutputFormat};

/// Trunca o hash do commit a 8 chars — mirror de `typst_utils::display_commit`
/// do vanilla (P796, `shell/cli.md` §"Decisão — número de versão do CLI").
/// `None` (sem `.git`, ex. build a partir de tarball) → `"unknown commit"`,
/// mesmo fallback do vanilla.
pub(super) fn display_commit(commit: Option<&'static str>) -> &'static str {
    const LENGTH: usize = 8;
    match commit {
        Some(s) => &s[..s.len().min(LENGTH)],
        None => "unknown commit",
    }
}

/// Decisão pura de resolução do path de output (Passo 120, ADR-0051).
///
/// Ordem de precedência:
/// 1. `output_flag` (passada via `-o/--output`) vence.
/// 2. `output` positional (se presente).
/// 3. Default derivado: `input.with_extension("pdf")`.
pub fn resolve_output_with(
    input: &std::path::Path,
    output: Option<&PathBuf>,
    output_flag: Option<&PathBuf>,
) -> PathBuf {
    output_flag
        .cloned()
        .or_else(|| output.cloned())
        .unwrap_or_else(|| input.with_extension("pdf"))
}

/// Decisão pura de resolução do formato de saída (P866).
///
/// Ordem de precedência (alinhada com vanilla `CompileConfig::new_impl`):
/// 1. `format_flag` (via `--format`) vence se presente.
/// 2. Extensão do path de `output` (flag `-o` ou positional) se for
///    `pdf`, `png`, `svg` ou `html` (case-insensitive).
/// 3. `default` (tipicamente `OutputFormat::Pdf`).
///
/// Função pura — não valida se o formato é suportado pelo backend;
/// essa decisão fica para L4.
pub fn resolve_output_format_with(
    format_flag: Option<&OutputFormat>,
    output: Option<&PathBuf>,
    default: OutputFormat,
) -> OutputFormat {
    if let Some(format) = format_flag {
        return *format;
    }
    output
        .and_then(|p| p.extension())
        .and_then(|ext| ext.to_str())
        .map(|ext| ext.to_ascii_lowercase())
        .and_then(|ext| match ext.as_str() {
            "pdf" => Some(OutputFormat::Pdf),
            "png" => Some(OutputFormat::Png),
            "svg" => Some(OutputFormat::Svg),
            "html" => Some(OutputFormat::Html),
            _ => None,
        })
        .unwrap_or(default)
}

/// Decisão pura de resolução do root directory (Passo 121, ADR-0051).
///
/// Ordem de precedência (alinhada com vanilla typst-cli):
/// 1. `--root` flag explícita vence.
/// 2. `input.parent()` se não vazio.
/// 3. Default `"."` (cwd).
///
/// Função pura — não verifica se o path existe (I/O é L3/L4).
pub fn resolve_root_with(root: Option<&PathBuf>, input: &Path) -> PathBuf {
    root.cloned()
        .or_else(|| {
            input
                .parent()
                .map(Path::to_path_buf)
                .filter(|p| !p.as_os_str().is_empty())
        })
        .unwrap_or_else(|| PathBuf::from("."))
}

/// Wrapper em torno de `resolve_colored_with` que lê env e tty.
pub(super) fn resolve_colored(choice: &ColorWhen) -> bool {
    resolve_colored_with(
        choice,
        std::env::var_os("NO_COLOR").is_some(),
        std::io::stderr().is_terminal(),
    )
}

/// Decisão pura de coloração — testável sem env mutation (ADR-0048).
///
/// Ordem de precedência:
/// 1. Flag explícita (`Always` / `Never`) vence tudo.
/// 2. Em `Auto`, `NO_COLOR` desactiva.
/// 3. Em `Auto` sem `NO_COLOR`, decide `is_tty`.
pub fn resolve_colored_with(
    choice: &ColorWhen,
    no_color_present: bool,
    is_tty: bool,
) -> bool {
    match choice {
        ColorWhen::Never => false,
        ColorWhen::Always => true,
        ColorWhen::Auto => !no_color_present && is_tty,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_colored_never_e_false() {
        assert!(!resolve_colored_with(&ColorWhen::Never, false, false));
        assert!(!resolve_colored_with(&ColorWhen::Never, true, false));
        assert!(!resolve_colored_with(&ColorWhen::Never, false, true));
        assert!(!resolve_colored_with(&ColorWhen::Never, true, true));
    }

    #[test]
    fn resolve_colored_always_e_true() {
        assert!(resolve_colored_with(&ColorWhen::Always, false, false));
        assert!(resolve_colored_with(&ColorWhen::Always, true, false));
        assert!(resolve_colored_with(&ColorWhen::Always, false, true));
        assert!(resolve_colored_with(&ColorWhen::Always, true, true));
    }

    #[test]
    fn resolve_colored_auto_sem_tty_e_false() {
        assert!(!resolve_colored_with(&ColorWhen::Auto, false, false));
    }

    #[test]
    fn resolve_colored_auto_com_tty_e_sem_no_color_e_true() {
        assert!(resolve_colored_with(&ColorWhen::Auto, false, true));
    }

    #[test]
    fn resolve_colored_auto_com_no_color_e_false() {
        assert!(!resolve_colored_with(&ColorWhen::Auto, true, true));
        assert!(!resolve_colored_with(&ColorWhen::Auto, true, false));
    }

    #[test]
    fn resolve_colored_always_vence_no_color() {
        assert!(resolve_colored_with(&ColorWhen::Always, true, false));
        assert!(resolve_colored_with(&ColorWhen::Always, true, true));
    }

    // ── resolve_output_with (pura — Passo 120, ADR-0051) ───────────────

    #[test]
    fn resolve_output_flag_vence_positional() {
        let input = PathBuf::from("in.typ");
        let positional = PathBuf::from("pos.pdf");
        let flag = PathBuf::from("flag.pdf");
        let out = resolve_output_with(&input, Some(&positional), Some(&flag));
        assert_eq!(out, PathBuf::from("flag.pdf"));
    }

    #[test]
    fn resolve_output_positional_usa_quando_sem_flag() {
        let input = PathBuf::from("in.typ");
        let positional = PathBuf::from("pos.pdf");
        let out = resolve_output_with(&input, Some(&positional), None);
        assert_eq!(out, PathBuf::from("pos.pdf"));
    }

    #[test]
    fn resolve_output_flag_usa_sem_positional() {
        let input = PathBuf::from("in.typ");
        let flag = PathBuf::from("flag.pdf");
        let out = resolve_output_with(&input, None, Some(&flag));
        assert_eq!(out, PathBuf::from("flag.pdf"));
    }

    #[test]
    fn resolve_output_ambos_omitidos_usa_default_derivado() {
        let input = PathBuf::from("in.typ");
        let out = resolve_output_with(&input, None, None);
        assert_eq!(out, PathBuf::from("in.pdf"));
    }

    #[test]
    fn resolve_output_default_com_path_completo() {
        // Path com directório preservado no default derivado.
        let input = PathBuf::from("/tmp/sub/file.typ");
        let out = resolve_output_with(&input, None, None);
        assert_eq!(out, PathBuf::from("/tmp/sub/file.pdf"));
    }

    #[test]
    fn resolve_output_default_sem_extensao_adiciona_pdf() {
        // Se input não tiver extensão, with_extension adiciona.
        let input = PathBuf::from("noext");
        let out = resolve_output_with(&input, None, None);
        assert_eq!(out, PathBuf::from("noext.pdf"));
    }

    // ── resolve_output_format_with (pura — P866) ───────────────────────

    #[test]
    fn resolve_output_format_flag_vence_extensao() {
        let flag = OutputFormat::Svg;
        let output = PathBuf::from("out.png");
        let fmt =
            resolve_output_format_with(Some(&flag), Some(&output), OutputFormat::Pdf);
        assert_eq!(fmt, OutputFormat::Svg);
    }

    #[test]
    fn resolve_output_format_detecta_png() {
        let output = PathBuf::from("simple.png");
        let fmt = resolve_output_format_with(None, Some(&output), OutputFormat::Pdf);
        assert_eq!(fmt, OutputFormat::Png);
    }

    #[test]
    fn resolve_output_format_detecta_svg() {
        let output = PathBuf::from("simple.svg");
        let fmt = resolve_output_format_with(None, Some(&output), OutputFormat::Pdf);
        assert_eq!(fmt, OutputFormat::Svg);
    }

    #[test]
    fn resolve_output_format_detecta_html() {
        let output = PathBuf::from("simple.html");
        let fmt = resolve_output_format_with(None, Some(&output), OutputFormat::Pdf);
        assert_eq!(fmt, OutputFormat::Html);
    }

    #[test]
    fn resolve_output_format_pdf_default() {
        // Sem flag e sem output, default é Pdf.
        let fmt = resolve_output_format_with(None, None, OutputFormat::Pdf);
        assert_eq!(fmt, OutputFormat::Pdf);

        // Output sem extensão reconhecida cai no default.
        let output = PathBuf::from("simple");
        let fmt = resolve_output_format_with(None, Some(&output), OutputFormat::Pdf);
        assert_eq!(fmt, OutputFormat::Pdf);
    }

    #[test]
    fn resolve_output_format_case_insensitive() {
        let output = PathBuf::from("simple.PNG");
        let fmt = resolve_output_format_with(None, Some(&output), OutputFormat::Pdf);
        assert_eq!(fmt, OutputFormat::Png);
    }

    // ── resolve_root_with (pura — Passo 121, ADR-0051) ─────────────────

    #[test]
    fn resolve_root_flag_vence_parent() {
        let input = PathBuf::from("/tmp/sub/file.typ");
        let flag = PathBuf::from("/custom/root");
        let out = resolve_root_with(Some(&flag), &input);
        assert_eq!(out, PathBuf::from("/custom/root"));
    }

    #[test]
    fn resolve_root_sem_flag_usa_parent_do_input() {
        let input = PathBuf::from("/tmp/sub/file.typ");
        let out = resolve_root_with(None, &input);
        assert_eq!(out, PathBuf::from("/tmp/sub"));
    }

    #[test]
    fn resolve_root_sem_flag_e_sem_parent_usa_dot() {
        // Input sem directório — `Path::parent()` devolve `Some("")`.
        // Filter rejeita vazio; fallback é `.`.
        let input = PathBuf::from("file.typ");
        let out = resolve_root_with(None, &input);
        assert_eq!(out, PathBuf::from("."));
    }
}

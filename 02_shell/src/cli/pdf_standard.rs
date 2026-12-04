//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/shell/cli/pdf_standard.md
//! @prompt-hash 4811d45a
//! @layer L2
//! @updated 2026-12-03
//!
//! `--pdf-standard` argument values (ADR-0109 atomization of `shell/cli.md`).

use typst_core::entities::document_format_options::PdfStandard;

/// **P1469** (escopo reduzido — contrato de linguagem) — os 17 nomes brutos
/// aceites por `--pdf-standard`, mesma ordem/grafia do `ValueEnum` clap do
/// vanilla ratificado (medido em `shell/cli.md` P1469: "possible values:
/// 1.4, 1.5, 1.6, 1.7, 2.0, a-1b, a-1a, a-2b, a-2u, a-2a, a-3b, a-3u, a-3a,
/// a-4, a-4f, a-4e, ua-1"). Newtype fino de L2 que só faz parsing sintático
/// (mensagem nativa do clap, incluindo `tip:` de sugestão por proximidade);
/// a validação de conflitos entre nomes pertence a `entities::
/// document_format_options::PdfStandards::new` (L1), consumida por
/// `infra/pipeline.md`/`wiring.md`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub(super) enum PdfStandardArg {
    #[value(name = "1.4")]
    V1_4,
    #[value(name = "1.5")]
    V1_5,
    #[value(name = "1.6")]
    V1_6,
    #[value(name = "1.7")]
    V1_7,
    #[value(name = "2.0")]
    V2_0,
    #[value(name = "a-1b")]
    A1b,
    #[value(name = "a-1a")]
    A1a,
    #[value(name = "a-2b")]
    A2b,
    #[value(name = "a-2u")]
    A2u,
    #[value(name = "a-2a")]
    A2a,
    #[value(name = "a-3b")]
    A3b,
    #[value(name = "a-3u")]
    A3u,
    #[value(name = "a-3a")]
    A3a,
    #[value(name = "a-4")]
    A4,
    #[value(name = "a-4f")]
    A4f,
    #[value(name = "a-4e")]
    A4e,
    #[value(name = "ua-1")]
    Ua1,
}

impl From<PdfStandardArg> for PdfStandard {
    fn from(value: PdfStandardArg) -> Self {
        match value {
            PdfStandardArg::V1_4 => PdfStandard::V1_4,
            PdfStandardArg::V1_5 => PdfStandard::V1_5,
            PdfStandardArg::V1_6 => PdfStandard::V1_6,
            PdfStandardArg::V1_7 => PdfStandard::V1_7,
            PdfStandardArg::V2_0 => PdfStandard::V2_0,
            PdfStandardArg::A1b => PdfStandard::A1b,
            PdfStandardArg::A1a => PdfStandard::A1a,
            PdfStandardArg::A2b => PdfStandard::A2b,
            PdfStandardArg::A2u => PdfStandard::A2u,
            PdfStandardArg::A2a => PdfStandard::A2a,
            PdfStandardArg::A3b => PdfStandard::A3b,
            PdfStandardArg::A3u => PdfStandard::A3u,
            PdfStandardArg::A3a => PdfStandard::A3a,
            PdfStandardArg::A4 => PdfStandard::A4,
            PdfStandardArg::A4f => PdfStandard::A4f,
            PdfStandardArg::A4e => PdfStandard::A4e,
            PdfStandardArg::Ua1 => PdfStandard::Ua1,
        }
    }
}

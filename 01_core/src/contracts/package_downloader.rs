//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/contracts/package_downloader.md
//! @prompt-hash 5e38c090
//! @layer L1
//! @updated 2026-07-15
//!
//! Contrato puro para download de pacotes Typst. A rede e o filesystem
//! ficam em L3; L1 só declara o trait e os tipos de erro de domínio.

use std::path::PathBuf;

use crate::entities::package_spec::{PackageSpec, PackageVersion};
use crate::entities::source_result::{Message, MessageArg, MessageKey};

/// Capacidade de descarregar um pacote para um directório local.
///
/// O trait é intencionalmente mínimo: recebe um `PackageSpec`, devolve o
/// caminho do directório onde o pacote foi extraído, ou um erro de domínio.
/// Quem implementa este trait é responsável por toda a I/O (HTTP, tar.gz,
/// escrita atómica), mantendo L1 livre de dependências de rede.
pub trait PackageDownloader: Send + Sync {
    /// Descarrega o pacote identificado por `spec` e devolve o caminho da
    /// sua raiz no filesystem local.
    fn download(&self, spec: &PackageSpec) -> Result<PathBuf, PackageDownloadError>;
}

/// Erro de domínio produzido por um `PackageDownloader`.
///
/// Nenhum tipo de biblioteca HTTP/IO cruza a fronteira; a implementação em
/// L3 converte os seus erros internos para este enum.
#[derive(Debug)]
pub enum PackageDownloadError {
    /// O pacote não existe no registo (404 no nome).
    NotFound(PackageSpec),
    /// O pacote existe, mas a versão pedida não; indica a versão mais
    /// recente conhecida.
    VersionNotFound {
        /// Especificação exacta que falhou.
        spec: PackageSpec,
        /// Versão mais recente disponível no registo.
        latest: PackageVersion,
    },
    /// Falha de rede ou resposta inválida do servidor.
    NetworkError {
        /// URL que falhou.
        url: String,
        /// The cause as a keyed message (ADR-0133).
        cause: Message,
    },
    /// Erro de I/O ao gravar ou mover o pacote localmente.
    IoError {
        /// Caminho onde ocorreu o erro.
        path: PathBuf,
        /// Causa legível.
        cause: String,
    },
}

impl PackageDownloadError {
    /// The error as a keyed message, for L2 to render (ADR-0133).
    pub fn message(&self) -> Message {
        match self {
            Self::NotFound(spec) => Message::new(
                MessageKey::PackageNotFound,
                vec![MessageArg::Text(spec.to_string())],
            ),
            Self::VersionNotFound { spec, latest } => Message::new(
                MessageKey::PackageVersionNotFound,
                vec![
                    MessageArg::Text(spec.version.to_string()),
                    MessageArg::Text(latest.to_string()),
                ],
            ),
            Self::NetworkError { cause, .. } => Message::new(
                MessageKey::FailedToDownloadPackage,
                vec![MessageArg::Nested(Box::new(cause.clone()))],
            ),
            Self::IoError { path, cause } => Message::new(
                MessageKey::FailedToDownloadPackageIo,
                vec![
                    MessageArg::Text(path.display().to_string()),
                    MessageArg::External(cause.clone()),
                ],
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entities::package_spec::{PackageSpec, PackageVersion};
    use crate::entities::source_result::{MessageArg, MessageKey};

    #[test]
    fn package_download_error_display_not_found() {
        let spec = PackageSpec {
            namespace: "preview".into(),
            name: "xyz".into(),
            version: PackageVersion { major: 1, minor: 0, patch: 0 },
        };
        let err = PackageDownloadError::NotFound(spec);
        assert_eq!(err.message().key, MessageKey::PackageNotFound);
    }

    #[test]
    fn package_download_error_display_version_not_found() {
        let spec = PackageSpec {
            namespace: "preview".into(),
            name: "fletcher".into(),
            version: PackageVersion { major: 99, minor: 99, patch: 99 },
        };
        let err = PackageDownloadError::VersionNotFound {
            spec,
            latest: PackageVersion { major: 0, minor: 5, patch: 8 },
        };
        let msg = err.message();
        assert_eq!(msg.key, MessageKey::PackageVersionNotFound);
        assert_eq!(
            msg.args,
            vec![MessageArg::Text("99.99.99".into()), MessageArg::Text("0.5.8".into())]
        );
    }
}

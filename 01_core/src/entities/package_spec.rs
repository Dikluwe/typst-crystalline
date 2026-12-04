//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/entities/package_spec.md
//! @prompt-hash 0de2994d
//! @layer L1
//! @updated 2026-03-22

use std::fmt;
use std::str::FromStr;

use crate::compiler::lexer::is_ident;
use crate::compiler::lexer::scanner::Scanner;
use crate::entities::source_result::{Message, MessageArg, MessageKey};

/// Identifica um pacote Typst pelo seu namespace, nome e versão.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PackageSpec {
    pub namespace: String,
    pub name: String,
    pub version: PackageVersion,
}

impl PackageSpec {
    /// Remove a versão, retornando um `VersionlessPackageSpec`.
    pub fn versionless(&self) -> VersionlessPackageSpec {
        VersionlessPackageSpec {
            namespace: self.namespace.clone(),
            name: self.name.clone(),
        }
    }
}

impl fmt::Display for PackageSpec {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "@{}/{}:{}", self.namespace, self.name, self.version)
    }
}

/// Identifica um pacote sem especificar a versão.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct VersionlessPackageSpec {
    pub namespace: String,
    pub name: String,
}

impl VersionlessPackageSpec {
    /// Preenche a versão para obter um `PackageSpec` completo.
    pub fn at(self, version: PackageVersion) -> PackageSpec {
        PackageSpec {
            namespace: self.namespace,
            name: self.name,
            version,
        }
    }
}

impl fmt::Display for VersionlessPackageSpec {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "@{}/{}", self.namespace, self.name)
    }
}

/// Versão semântica de um pacote Typst.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PackageVersion {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
}

impl fmt::Display for PackageVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

/// Erro ao fazer parse de um `PackageSpec` ou `PackageVersion`: a mensagem
/// com chave (ADR-0133), que L2 renderiza.
#[derive(Debug)]
pub struct PackageSpecError(pub Message);

impl FromStr for PackageSpec {
    type Err = PackageSpecError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut sc = Scanner::new(s);

        // namespace: @name/
        if !sc.eat_if('@') {
            return Err(PackageSpecError(Message::plain(
                MessageKey::PackageSpecMissingAt,
            )));
        }
        let namespace = sc.eat_until('/');
        if namespace.is_empty() {
            return Err(PackageSpecError(Message::plain(
                MessageKey::PackageSpecMissingNamespace,
            )));
        }
        if !is_ident(namespace) {
            return Err(PackageSpecError(Message::new(
                MessageKey::PackageSpecInvalidNamespace,
                vec![MessageArg::Text(namespace.to_string())],
            )));
        }

        // name: name:
        sc.eat_if('/');
        let name = sc.eat_until(':');
        if name.is_empty() {
            return Err(PackageSpecError(Message::plain(
                MessageKey::PackageSpecMissingName,
            )));
        }
        if !is_ident(name) {
            return Err(PackageSpecError(Message::new(
                MessageKey::PackageSpecInvalidName,
                vec![MessageArg::Text(name.to_string())],
            )));
        }

        // version: x.y.z
        sc.eat_if(':');
        let version_str = sc.after();
        if version_str.is_empty() {
            return Err(PackageSpecError(Message::plain(
                MessageKey::PackageSpecMissingVersion,
            )));
        }
        let version = version_str
            .parse::<PackageVersion>()
            .map_err(|e| PackageSpecError(e.0))?;

        Ok(Self {
            namespace: namespace.to_owned(),
            name: name.to_owned(),
            version,
        })
    }
}

/// Erro ao fazer parse de uma `PackageVersion`: a mensagem com chave (ADR-0133).
#[derive(Debug)]
pub struct PackageVersionError(pub Message);

impl FromStr for PackageVersion {
    type Err = PackageVersionError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut parts = s.split('.');
        let mut next = |kind: &str| -> Result<u32, PackageVersionError> {
            let part = parts.next().filter(|s| !s.is_empty()).ok_or_else(|| {
                PackageVersionError(Message::new(
                    MessageKey::PackageVersionMissingComponent,
                    vec![MessageArg::Name(kind.to_string())],
                ))
            })?;
            part.parse::<u32>().map_err(|_| {
                PackageVersionError(Message::new(
                    MessageKey::PackageVersionInvalidComponent,
                    vec![
                        MessageArg::Text(part.to_string()),
                        MessageArg::Name(kind.to_string()),
                    ],
                ))
            })
        };
        let major = next("major")?;
        let minor = next("minor")?;
        let patch = next("patch")?;
        if let Some(rest) = parts.next() {
            return Err(PackageVersionError(Message::new(
                MessageKey::PackageVersionUnexpectedComponent,
                vec![MessageArg::Text(rest.to_string())],
            )));
        }
        Ok(Self { major, minor, patch })
    }
}

/// Limite de versão para especificações de compatibilidade.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct VersionBound {
    pub major: u32,
    pub minor: Option<u32>,
    /// Só pode estar presente se `minor` também estiver.
    pub patch: Option<u32>,
}

impl VersionBound {
    /// Verifica se `version` satisfaz este limite.
    ///
    /// Componentes ausentes no bound são ignorados (wildcard).
    pub fn matches(&self, v: &PackageVersion) -> bool {
        v.major == self.major
            && self.minor.is_none_or(|m| v.minor == m)
            && self.patch.is_none_or(|p| v.patch == p)
    }
}

impl fmt::Display for VersionBound {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.major)?;
        if let Some(minor) = self.minor {
            write!(f, ".{minor}")?;
        }
        if let Some(patch) = self.patch {
            write!(f, ".{patch}")?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn preview_algo_010() -> PackageSpec {
        PackageSpec {
            namespace: "preview".to_string(),
            name: "algo".to_string(),
            version: PackageVersion { major: 0, minor: 1, patch: 0 },
        }
    }

    #[test]
    fn package_spec_display() {
        assert_eq!(preview_algo_010().to_string(), "@preview/algo:0.1.0");
    }

    #[test]
    fn package_spec_from_str_preview_cetz() {
        // P681 — parsing de `@preview/<name>:<version>` (sonda mínima; base para
        // a resolução offline de pacotes em cache).
        let spec = "@preview/cetz:0.2.2".parse::<PackageSpec>().unwrap();
        assert_eq!(spec.namespace, "preview");
        assert_eq!(spec.name, "cetz");
        assert_eq!(spec.version, PackageVersion { major: 0, minor: 2, patch: 2 });
        assert_eq!(spec.to_string(), "@preview/cetz:0.2.2");
    }

    #[test]
    fn package_spec_from_str_err_sem_arroba() {
        let err = "preview/cetz:0.2.2".parse::<PackageSpec>().unwrap_err();
        assert_eq!(err.0, Message::plain(MessageKey::PackageSpecMissingAt));
    }

    #[test]
    fn package_spec_from_str_err_namespace_vazio() {
        let err = "@/cetz:0.2.2".parse::<PackageSpec>().unwrap_err();
        assert_eq!(err.0, Message::plain(MessageKey::PackageSpecMissingNamespace));
    }

    #[test]
    fn package_spec_from_str_err_nome_vazio() {
        let err = "@preview/:0.2.2".parse::<PackageSpec>().unwrap_err();
        assert_eq!(err.0, Message::plain(MessageKey::PackageSpecMissingName));
    }

    #[test]
    fn package_spec_from_str_err_namespace_invalido() {
        let err = "@pre view/cetz:0.2.2".parse::<PackageSpec>().unwrap_err();
        assert_eq!(
            err.0,
            Message::new(
                MessageKey::PackageSpecInvalidNamespace,
                vec![MessageArg::Text("pre view".into())]
            )
        );
    }

    #[test]
    fn package_spec_from_str_err_nome_invalido() {
        let err = "@preview/ce tz:0.2.2".parse::<PackageSpec>().unwrap_err();
        assert_eq!(
            err.0,
            Message::new(
                MessageKey::PackageSpecInvalidName,
                vec![MessageArg::Text("ce tz".into())]
            )
        );
    }

    #[test]
    fn package_spec_from_str_err_sem_versao() {
        let err = "@preview/cetz".parse::<PackageSpec>().unwrap_err();
        assert_eq!(err.0, Message::plain(MessageKey::PackageSpecMissingVersion));
    }

    #[test]
    fn package_version_display() {
        let v = PackageVersion { major: 1, minor: 2, patch: 3 };
        assert_eq!(v.to_string(), "1.2.3");
    }

    #[test]
    fn package_version_from_str_ok() {
        let v = "1.2.3".parse::<PackageVersion>().unwrap();
        assert_eq!(v.major, 1);
        assert_eq!(v.minor, 2);
        assert_eq!(v.patch, 3);
    }

    #[test]
    fn package_version_from_str_err_non_numeric() {
        let err = "1.x.3".parse::<PackageVersion>().unwrap_err();
        assert_eq!(
            err.0,
            Message::new(
                MessageKey::PackageVersionInvalidComponent,
                vec![MessageArg::Text("x".into()), MessageArg::Name("minor".into())]
            )
        );
    }

    #[test]
    fn package_version_from_str_err_too_few_parts() {
        let err = "1.2".parse::<PackageVersion>().unwrap_err();
        assert_eq!(
            err.0,
            Message::new(
                MessageKey::PackageVersionMissingComponent,
                vec![MessageArg::Name("patch".into())]
            )
        );
    }

    #[test]
    fn package_version_from_str_err_too_many_parts() {
        let err = "1.2.3.4".parse::<PackageVersion>().unwrap_err();
        assert_eq!(
            err.0,
            Message::new(
                MessageKey::PackageVersionUnexpectedComponent,
                vec![MessageArg::Text("4".into())]
            )
        );
    }

    #[test]
    fn package_version_ord() {
        let v1 = PackageVersion { major: 1, minor: 0, patch: 0 };
        let v2 = PackageVersion { major: 2, minor: 0, patch: 0 };
        assert!(v1 < v2);
        assert!(v2 > v1);
    }

    #[test]
    fn version_bound_matches_minor_any_patch() {
        let bound = VersionBound { major: 1, minor: Some(2), patch: None };
        assert!(bound.matches(&PackageVersion { major: 1, minor: 2, patch: 5 }));
        assert!(bound.matches(&PackageVersion { major: 1, minor: 2, patch: 0 }));
    }

    #[test]
    fn version_bound_matches_false_different_minor() {
        let bound = VersionBound { major: 1, minor: Some(2), patch: None };
        assert!(!bound.matches(&PackageVersion { major: 1, minor: 3, patch: 0 }));
    }

    #[test]
    fn package_spec_ne_when_version_differs() {
        let a = preview_algo_010();
        let b = PackageSpec {
            version: PackageVersion { major: 0, minor: 2, patch: 0 },
            ..a.clone()
        };
        assert_ne!(a, b);
    }

    #[test]
    fn versionless_from_package_spec() {
        let spec = preview_algo_010();
        let vl = spec.versionless();
        assert_eq!(vl.namespace, "preview");
        assert_eq!(vl.name, "algo");
    }

    #[test]
    fn versionless_display() {
        let vl = VersionlessPackageSpec {
            namespace: "preview".to_string(),
            name: "algo".to_string(),
        };
        assert_eq!(vl.to_string(), "@preview/algo");
    }
}

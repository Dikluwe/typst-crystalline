//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/infra/project_init.md
//! @prompt-hash eca5f1cb
//! @layer L3

use std::fs;
use std::path::{Component, Path, PathBuf};

use typst_core::contracts::package_downloader::PackageDownloader;
use typst_core::entities::package_spec::{
    PackageSpec, PackageVersion, VersionlessPackageSpec,
};
use typst_core::entities::source_result::{Message, MessageArg, MessageKey};

use crate::package_downloader::HttpPackageDownloader;

pub struct InitResult {
    pub destination: PathBuf,
    pub entrypoint: PathBuf,
    pub spec: PackageSpec,
}

pub fn initialize(
    template: &str,
    destination: Option<PathBuf>,
    custom_ca: Option<PathBuf>,
) -> Result<InitResult, Message> {
    let (spec, package_dir) = resolve_package(template, custom_ca)?;
    let destination = destination.unwrap_or_else(|| PathBuf::from(&spec.name));
    if destination.exists() {
        return Err(Message::new(
            MessageKey::DestinationAlreadyExists,
            vec![MessageArg::Text(destination.display().to_string())],
        ));
    }

    let manifest_path = package_dir.join("typst.toml");
    let manifest_text = fs::read_to_string(&manifest_path)
        .map_err(|_| Message::plain(MessageKey::TemplateManifestUnreadable))?;
    let manifest: toml::Value = manifest_text
        .parse()
        .map_err(|_| Message::plain(MessageKey::TemplateManifestInvalid))?;
    validate_identity(&manifest, &spec)?;
    let template_table = manifest
        .get("template")
        .and_then(toml::Value::as_table)
        .ok_or_else(|| Message::plain(MessageKey::TemplateSectionMissing))?;
    let template_path = relative_path(template_table, "path")?;
    let entrypoint = relative_path(template_table, "entrypoint")?;

    let package_root = package_dir
        .canonicalize()
        .map_err(|_| Message::plain(MessageKey::TemplatePackageInaccessible))?;
    let source = package_root.join(&template_path);
    let source = source
        .canonicalize()
        .map_err(|_| Message::plain(MessageKey::TemplatePathMissing))?;
    if !source.starts_with(&package_root) || !source.is_dir() {
        return Err(Message::plain(MessageKey::TemplatePathEscapes));
    }
    let source_entrypoint = source.join(&entrypoint);
    let source_entrypoint = source_entrypoint
        .canonicalize()
        .map_err(|_| Message::plain(MessageKey::TemplateEntrypointMissing))?;
    if !source_entrypoint.starts_with(&source) || !source_entrypoint.is_file() {
        return Err(Message::plain(MessageKey::TemplateEntrypointEscapes));
    }

    let parent = destination
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    if !parent.is_dir() {
        return Err(Message::new(
            MessageKey::DestinationParentMissing,
            vec![MessageArg::Text(parent.display().to_string())],
        ));
    }
    let leaf = destination
        .file_name()
        .ok_or_else(|| Message::plain(MessageKey::DestinationNeedsName))?;
    let staging = parent.join(format!(
        ".{}.typst-init-{}-{:08x}",
        leaf.to_string_lossy(),
        std::process::id(),
        fastrand::u32(..),
    ));
    let guard = StagingGuard(staging.clone());
    fs::create_dir(&staging).map_err(|error| {
        Message::new(
            MessageKey::FailedToCreateStaging,
            vec![MessageArg::External(error.to_string())],
        )
    })?;
    copy_tree(&source, &staging)?;
    fs::rename(&staging, &destination).map_err(|error| {
        Message::new(
            MessageKey::FailedToFinalizeProject,
            vec![MessageArg::External(error.to_string())],
        )
    })?;
    std::mem::forget(guard);

    Ok(InitResult {
        destination: destination.clone(),
        entrypoint: destination.join(entrypoint),
        spec,
    })
}

fn resolve_package(
    raw: &str,
    custom_ca: Option<PathBuf>,
) -> Result<(PackageSpec, PathBuf), Message> {
    let spec = match raw.parse::<PackageSpec>() {
        Ok(spec) => spec,
        Err(error) if error.0.key == MessageKey::PackageSpecMissingVersion => {
            let parsed = format!("{raw}:0.0.0")
                .parse::<PackageSpec>()
                .map_err(|error| error.0)?;
            let versionless =
                VersionlessPackageSpec { namespace: parsed.namespace, name: parsed.name };
            let version = latest_version(&versionless, custom_ca.clone())?;
            versionless.at(version)
        }
        Err(error) => return Err(error.0),
    };

    for base in package_roots(true) {
        let candidate = base
            .join(&spec.namespace)
            .join(&spec.name)
            .join(spec.version.to_string());
        if candidate.is_dir() {
            return Ok((spec, candidate));
        }
    }
    if spec.namespace == "preview" {
        let cache = package_cache_root()
            .ok_or_else(|| Message::plain(MessageKey::PackageCacheUnavailable))?;
        let downloader = HttpPackageDownloader::new(cache).with_custom_ca(custom_ca);
        let directory = downloader.download(&spec).map_err(|error| error.message())?;
        return Ok((spec, directory));
    }
    Err(Message::new(
        MessageKey::PackageNotFound,
        vec![MessageArg::Text(spec.to_string())],
    ))
}

fn latest_version(
    spec: &VersionlessPackageSpec,
    custom_ca: Option<PathBuf>,
) -> Result<PackageVersion, Message> {
    if spec.namespace == "preview" {
        let cache = package_cache_root()
            .ok_or_else(|| Message::plain(MessageKey::PackageCacheUnavailable))?;
        return HttpPackageDownloader::new(cache)
            .with_custom_ca(custom_ca)
            .latest_version(&spec.name)?
            .ok_or_else(|| {
                Message::new(
                    MessageKey::PackageNotFound,
                    vec![MessageArg::Text(spec.to_string())],
                )
            });
    }
    let data = package_data_root()
        .ok_or_else(|| Message::plain(MessageKey::PackageDataUnavailable))?;
    let versions = data.join(&spec.namespace).join(&spec.name);
    let mut latest = None;
    if let Ok(entries) = fs::read_dir(versions) {
        for entry in entries.flatten() {
            if let Some(version) =
                entry.file_name().to_str().and_then(|name| name.parse().ok())
            {
                latest = Some(
                    latest
                        .map_or(version, |current: PackageVersion| current.max(version)),
                );
            }
        }
    }
    latest.ok_or_else(|| {
        Message::new(
            MessageKey::PackageNotFound,
            vec![MessageArg::Text(spec.to_string())],
        )
    })
}

fn validate_identity(manifest: &toml::Value, spec: &PackageSpec) -> Result<(), Message> {
    let package = manifest
        .get("package")
        .and_then(toml::Value::as_table)
        .ok_or_else(|| Message::plain(MessageKey::ManifestNoPackageSection))?;
    let name = package.get("name").and_then(toml::Value::as_str);
    let version = package.get("version").and_then(toml::Value::as_str);
    if name != Some(spec.name.as_str())
        || version != Some(spec.version.to_string().as_str())
    {
        return Err(Message::plain(MessageKey::TemplateIdentityMismatch));
    }
    Ok(())
}

fn relative_path(
    table: &toml::map::Map<String, toml::Value>,
    key: &str,
) -> Result<PathBuf, Message> {
    let value = table.get(key).and_then(toml::Value::as_str).ok_or_else(|| {
        Message::new(
            MessageKey::TemplateFieldMissing,
            vec![MessageArg::Name(key.to_string())],
        )
    })?;
    let path = PathBuf::from(value);
    if path.as_os_str().is_empty()
        || path.is_absolute()
        || path.components().any(|part| {
            matches!(
                part,
                Component::ParentDir | Component::RootDir | Component::Prefix(_)
            )
        })
    {
        return Err(Message::new(
            MessageKey::TemplateFieldNotRelative,
            vec![MessageArg::Name(key.to_string())],
        ));
    }
    Ok(path)
}

fn copy_tree(source: &Path, destination: &Path) -> Result<(), Message> {
    let external = |error: std::io::Error, key: MessageKey| {
        Message::new(key, vec![MessageArg::External(error.to_string())])
    };
    for entry in fs::read_dir(source)
        .map_err(|error| external(error, MessageKey::FailedToReadTemplate))?
    {
        let entry =
            entry.map_err(|error| external(error, MessageKey::FailedToReadTemplate))?;
        let kind = entry
            .file_type()
            .map_err(|error| external(error, MessageKey::FailedToInspectTemplate))?;
        let target = destination.join(entry.file_name());
        if kind.is_symlink() {
            return Err(Message::plain(MessageKey::TemplateHasSymlink));
        } else if kind.is_dir() {
            fs::create_dir(&target).map_err(|error| {
                external(error, MessageKey::FailedToCreateTemplateDirectory)
            })?;
            copy_tree(&entry.path(), &target)?;
        } else if kind.is_file() {
            fs::copy(entry.path(), target)
                .map_err(|error| external(error, MessageKey::FailedToCopyTemplateFile))?;
        }
    }
    Ok(())
}

fn package_data_root() -> Option<PathBuf> {
    std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share"))
        })
        .map(|root| root.join("typst/packages"))
}

fn package_cache_root() -> Option<PathBuf> {
    std::env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".cache"))
        })
        .map(|root| root.join("typst/packages"))
}

fn package_roots(include_cache: bool) -> Vec<PathBuf> {
    package_data_root()
        .into_iter()
        .chain(include_cache.then(package_cache_root).flatten())
        .collect()
}

struct StagingGuard(PathBuf);

impl Drop for StagingGuard {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

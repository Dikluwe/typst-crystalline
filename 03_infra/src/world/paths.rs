//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/infra/world/paths.md
//! @prompt-hash 5b879ec0
//! @layer L3
//! @updated 2026-09-26

use super::SystemWorld;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use typst_core::contracts::world::World;
use typst_core::entities::bib_entry::BibEntry;
use typst_core::entities::file_id::FileId;
use typst_core::entities::path::{PathError, RootedPath, VirtualPath, VirtualRoot};
use typst_core::entities::source::Source;
use typst_core::entities::source_result::{Message, MessageArg, MessageKey};
use typst_core::entities::world_types::FileResult;

impl SystemWorld {
    /// Directório raiz do projecto.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Directório do ficheiro identificado por `id`.
    /// Retorna a raiz se o FileId não estiver registado.
    pub(super) fn directory_of(&self, id: FileId) -> FileResult<PathBuf> {
        Ok(self
            .slots
            .lock()
            .map_err(|_| super::cache::poisoned("source slots"))?
            .get(&id)
            .and_then(|s| s.path.parent().map(|p| p.to_path_buf()))
            .unwrap_or_else(|| self.root.clone()))
    }

    /// **P686/P772b** — Path registado para `id`, se existir.
    /// Público para permitir ao formatter de diagnósticos (L4) mostrar o
    /// path correcto em spans cross-file.
    pub fn path_of(&self, id: FileId) -> FileResult<Option<PathBuf>> {
        Ok(self
            .slots
            .lock()
            .map_err(|_| super::cache::poisoned("source slots"))?
            .get(&id)
            .map(|s| s.path.clone()))
    }

    fn realize_rooted(&self, path: &RootedPath) -> Result<PathBuf, Message> {
        let root = self.physical_root(path.root())?;
        let relative = path.vpath().get_with_slash().trim_start_matches('/');
        let physical = root.join(relative);
        if !physical.starts_with(&root) {
            return Err(Message::plain(MessageKey::PathEscapesSandbox));
        }
        Ok(physical)
    }

    /// **P686** — Resolve `path` de um `#import`/`#include` contra `current_file`.
    ///
    /// - Absoluto (`/...`): base = raiz do pacote de `current_file` se existir,
    ///   senão `self.root` (raiz do projecto); junta `path` sem a barra inicial.
    /// - Relativo: `directory_of(current_file).join(path)` (sem regressão).
    fn resolve_physical_path(
        &self,
        current_file: FileId,
        path: &str,
    ) -> Result<PathBuf, Message> {
        if let Some(rest) = path.strip_prefix('/') {
            let base = self
                .path_of(current_file)
                .map_err(|error| error.message())?
                .and_then(|p| self.package_root_of(&p))
                .unwrap_or_else(|| self.root.clone());
            Ok(base.join(rest))
        } else {
            Ok(self
                .directory_of(current_file)
                .map_err(|error| error.message())?
                .join(path))
        }
    }

    /// **P450** — Carrega um ficheiro `.bib` do disco e parseia-o com o
    /// parser BibTeX minimal do núcleo.
    pub fn load_bibliography(
        &self,
        current_file: FileId,
        path: &str,
    ) -> Result<Vec<BibEntry>, Message> {
        let bytes = self.read_bytes(current_file, path)?;
        let text = std::str::from_utf8(&bytes)
            .map_err(|_| Message::plain(MessageKey::FileInvalidUtf8))?;
        typst_core::compiler::eval::bibtex::parse_bibtex(text).map_err(|e| {
            Message::new(
                MessageKey::FailedToParse,
                vec![
                    MessageArg::Name("BibTeX".into()),
                    MessageArg::Nested(Box::new(e.message)),
                ],
            )
        })
    }

    pub(super) fn world_resolve_path(
        &self,
        current_file: FileId,
        path: &str,
    ) -> Result<RootedPath, Message> {
        let current = self
            .path_of(current_file)
            .map_err(|error| error.message())?
            .ok_or_else(|| Message::plain(MessageKey::CannotAccessFileSystem))?;
        let (root, physical_root) = match self.package_identity_of(&current) {
            Some((spec, root)) => (VirtualRoot::Package(spec), root),
            None => (VirtualRoot::Project, self.root.clone()),
        };
        let relative = current
            .strip_prefix(&physical_root)
            .map_err(|_| Message::plain(MessageKey::CurrentFileOutsideSandbox))?;
        let current_virtual =
            VirtualPath::new(&format!("/{}", relative.to_string_lossy()))
                .map_err(|_| Message::plain(MessageKey::CurrentFileInvalidVirtualPath))?;
        let base = match current_virtual.parent() {
            Some(base) => base,
            None => VirtualPath::new("/")
                .map_err(|_| Message::plain(MessageKey::InvalidRootVirtualPath))?,
        };
        let vpath = base.join(path).map_err(|error| match error {
            PathError::Escapes => Message::new(
                MessageKey::PathEscapesRoot,
                vec![
                    MessageArg::Repr(format!("\"{path}\"")),
                    MessageArg::Name(
                        if matches!(root, VirtualRoot::Package(_)) {
                            "package"
                        } else {
                            "project"
                        }
                        .into(),
                    ),
                ],
            ),
            PathError::Backslash => Message::plain(MessageKey::PathBackslash),
        })?;
        Ok(RootedPath::new(root, vpath))
    }

    pub(super) fn world_read_path(
        &self,
        path: &RootedPath,
    ) -> Result<Arc<Vec<u8>>, Message> {
        let full_path = self.realize_rooted(path)?;
        let id = self.register_file(full_path).map_err(|error| error.message())?;
        // The language propagates the `FileError` verbatim (ADR-0107).
        self.read_bytes_cached(id).map_err(|error| error.message())
    }

    pub(super) fn world_include_path(
        &self,
        path: &RootedPath,
    ) -> Result<Source, Message> {
        let full_path = self.realize_rooted(path)?;
        let id = self.register_file(full_path).map_err(|error| error.message())?;
        self.source(id).map_err(|error| error.message())
    }

    pub(super) fn world_read_bytes(
        &self,
        current_file: FileId,
        path: &str,
    ) -> Result<std::sync::Arc<Vec<u8>>, Message> {
        let full_path = self.resolve_physical_path(current_file, path)?;
        // P876 — regista o ficheiro para obter um FileId canónico e partilhar
        // o mesmo `Arc<Vec<u8>>` entre chamadas repetidas ao mesmo ficheiro.
        // Isso permite que a deduplicação por `Arc::as_ptr` no exportador PDF
        // funcione para múltiplos `#image("...")` do mesmo ficheiro.
        let id = self.register_file(full_path).map_err(|error| error.message())?;
        // P819 — the language's `FileError` text (`typst-library/src/diag.rs`)
        // is the observable (ADR-0107); `plugin()` and `read()` propagate it.
        self.read_bytes_cached(id).map_err(|error| error.message())
    }

    pub(super) fn world_include_source(
        &self,
        current_file: FileId,
        path: &str,
    ) -> Result<typst_core::entities::source::Source, Message> {
        let abs_path = self.resolve_physical_path(current_file, path)?;
        let id = self.register_file(abs_path).map_err(|error| error.message())?;
        self.source(id).map_err(|error| error.message())
    }
}

//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/infra/world/cache.md
//! @prompt-hash a927f785
//! @layer L3
//! @updated 2026-10-08

use super::SystemWorld;
use std::num::NonZeroU16;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};
use typst_core::entities::file_id::FileId;
use typst_core::entities::source::Source;
use typst_core::entities::source_result::{Message, MessageArg, MessageKey, SourceResult};
use typst_core::entities::world_types::{Bytes, FileError, FileResult};

/// `Source::new` numbers spans in `2..2^47`, so its only error
/// (`SourceSpansNotNumberable`) needs a tree of more than 2^47 nodes, which no
/// address space holds. The path cannot reach the user. The diagnostics are
/// keyed (ADR-0133) and L3 cannot render them, so this returns a fixed
/// `FileError` of its own key instead.
pub(super) fn source_from_result(result: SourceResult<Source>) -> FileResult<Source> {
    result.map_err(|_| FileError::Keyed(Message::plain(MessageKey::SourceSpansNotNumbered)))
}

pub(super) fn poisoned(resource: &str) -> FileError {
    FileError::Keyed(Message::new(
        MessageKey::FileLockPoisoned,
        vec![MessageArg::Name(resource.to_owned())],
    ))
}

/// The error of the identity counter running out.
fn counter_exhausted() -> FileError {
    FileError::Keyed(Message::plain(MessageKey::FileIdCounterExhausted))
}

/// The language's `FileError::from_io`: the OS error mapped to its variant;
/// the OS's own text stays external.
pub(super) fn file_error_from_io(error: &std::io::Error, path: &Path) -> FileError {
    match error.kind() {
        std::io::ErrorKind::NotFound => FileError::NotFound(path.to_path_buf()),
        _ if path.is_dir() => FileError::IsDirectory,
        std::io::ErrorKind::PermissionDenied => FileError::AccessDenied,
        std::io::ErrorKind::InvalidData
            if error.to_string().contains("stream did not contain valid UTF-8") =>
        {
            FileError::InvalidUtf8
        }
        _ => FileError::Other(Some(Message::external(error.to_string()))),
    }
}

/// Slot de source com carregamento lazy e thread-safe.
///
/// `OnceLock` garante que o ficheiro é lido no máximo uma vez,
/// mesmo com acessos concorrentes. TOCTOU-safe: a leitura acontece
/// dentro do `get_or_init` sem race condition.
pub(super) struct SourceSlot {
    id: FileId,
    pub(super) path: PathBuf,
    source: OnceLock<FileResult<Source>>,
    session: Option<Arc<super::SourceSession>>,
}

impl SourceSlot {
    pub(super) fn new(id: FileId, path: PathBuf) -> Self {
        Self { id, path, source: OnceLock::new(), session: None }
    }

    pub(super) fn with_session(
        id: FileId,
        path: PathBuf,
        session: Option<Arc<super::SourceSession>>,
    ) -> Self {
        let mut slot = Self::new(id, path);
        slot.session = session;
        slot
    }

    pub(super) fn synthetic(id: FileId, path: PathBuf, text: String) -> Self {
        Self {
            id,
            path,
            source: OnceLock::from(source_from_result(Source::new(id, text))),
            session: None,
        }
    }

    fn from_source(path: PathBuf, source: Source) -> Self {
        Self {
            id: source.id(),
            path,
            source: OnceLock::from(Ok(source)),
            session: None,
        }
    }

    /// Carrega o source do disco (apenas na primeira chamada).
    pub(super) fn get(&self) -> FileResult<Source> {
        self.source
            .get_or_init(|| {
                let text = std::fs::read_to_string(&self.path)
                    .map_err(|e| file_error_from_io(&e, &self.path))?;
                if let Some(session) = &self.session {
                    if let Ok(path) = self.path.canonicalize() {
                        return session.get_or_parse(path, self.id, text);
                    }
                }
                source_from_result(Source::new(self.id, text))
            })
            .clone()
    }
}
impl SystemWorld {
    /// Regista um path e retorna o `FileId` correspondente
    /// (cria novo slot se o path ainda não estava registado).
    pub fn register_file(&self, path: PathBuf) -> FileResult<FileId> {
        let canon = path.canonicalize().unwrap_or(path);
        let existing = self
            .path_to_id
            .lock()
            .map_err(|_| poisoned("file identity registry"))?
            .get(&canon)
            .copied();
        if let Some(id) = existing {
            return Ok(id);
        }
        let mut next =
            self.next_id.lock().map_err(|_| poisoned("file identity counter"))?;
        let mut identities = self
            .path_to_id
            .lock()
            .map_err(|_| poisoned("file identity registry"))?;
        if let Some(&id) = identities.get(&canon) {
            return Ok(id);
        }
        let raw = u16::try_from(*next)
            .ok()
            .and_then(NonZeroU16::new)
            .ok_or_else(counter_exhausted)?;
        let advanced = next
            .checked_add(1)
            .ok_or_else(counter_exhausted)?;
        let id = FileId::from_raw(raw);
        let mut slots = self.slots.lock().map_err(|_| poisoned("source slots"))?;
        slots.insert(
            id,
            Arc::new(SourceSlot::with_session(
                id,
                canon.clone(),
                self.source_session.clone(),
            )),
        );
        identities.insert(canon, id);
        *next = advanced;
        Ok(id)
    }

    /// Registra uma expressão code sem criar uma dependência física.
    pub fn source_for_expression(&self, text: String) -> FileResult<Source> {
        let mut next =
            self.next_id.lock().map_err(|_| poisoned("file identity counter"))?;
        let raw = u16::try_from(*next)
            .ok()
            .and_then(NonZeroU16::new)
            .ok_or_else(counter_exhausted)?;
        let id = FileId::from_raw(raw);
        let advanced = next
            .checked_add(1)
            .ok_or_else(counter_exhausted)?;
        let bytes = Arc::new(text.as_bytes().to_vec());
        let source = source_from_result(Source::new_with_parser(
            id,
            text,
            typst_core::compiler::parse::parse_code,
        ))?;
        // Byte reads acquire read_cache before slots. Keep the same order,
        // publishing both entries before any reader can observe the new id.
        let mut bytes_cache =
            self.read_cache.lock().map_err(|_| poisoned("source bytes cache"))?;
        let mut slots = self.slots.lock().map_err(|_| poisoned("source slots"))?;
        bytes_cache.insert(id, bytes);
        slots.insert(
            id,
            Arc::new(SourceSlot::from_source(
                self.root.join("<input-expression>"),
                source.clone(),
            )),
        );
        *next = advanced;
        Ok(source)
    }

    /// Returns the filesystem dependencies registered while compiling.
    ///
    /// The set contains the main source and every source/asset resolved through
    /// this world. Sorting makes the inventory deterministic for watch mode.
    pub fn dependencies(&self) -> FileResult<Vec<PathBuf>> {
        let mut paths = self
            .path_to_id
            .lock()
            .map_err(|_| poisoned("file identity registry"))?
            .keys()
            .cloned()
            .collect::<Vec<_>>();
        paths.sort();
        paths.dedup();
        Ok(paths)
    }

    /// **P876** — Lê bytes do disco e embrulha o erro no formato usado por
    /// `file()` (vanilla `FileError`).
    fn load_file_bytes(&self, path: &Path) -> FileResult<Arc<Vec<u8>>> {
        let data = std::fs::read(path).map_err(|e| file_error_from_io(&e, path))?;
        Ok(Arc::new(data))
    }

    /// **P876** — Devolve os bytes de `id` a partir do cache `read_cache`,
    /// lendo do disco apenas na primeira vez.
    pub(super) fn read_bytes_cached(&self, id: FileId) -> FileResult<Arc<Vec<u8>>> {
        let mut cache =
            self.read_cache.lock().map_err(|_| poisoned("source bytes cache"))?;
        if let Some(arc) = cache.get(&id) {
            return Ok(Arc::clone(arc));
        }
        let path = self
            .slots
            .lock()
            .map_err(|_| poisoned("source slots"))?
            .get(&id)
            .map(|s| s.path.clone())
            .ok_or_else(|| FileError::NotFound(PathBuf::new()))?;
        let arc = self.load_file_bytes(&path)?;
        cache.insert(id, Arc::clone(&arc));
        Ok(arc)
    }

    pub(super) fn world_source(&self, id: FileId) -> FileResult<Source> {
        let slot = self
            .slots
            .lock()
            .map_err(|_| poisoned("source slots"))?
            .get(&id)
            .cloned();
        slot.ok_or_else(|| FileError::NotFound(PathBuf::new()))?.get()
    }

    pub(super) fn world_file(&self, id: FileId) -> FileResult<Bytes> {
        // P876 — usa o cache de bytes para evitar releituras do disco.
        let arc = self.read_bytes_cached(id)?;
        Ok(Bytes::new(arc.as_ref().clone()))
    }
}

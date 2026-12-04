//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/primitives_constructors.md
//! @prompt-hash 6a2730bf
//! @layer L1
//! @updated 2026-08-23
//!
//! Hub estático dos construtores primitivos atomizados no Passo 1140.1-A.

mod array;
mod decimal;
mod duration;
mod version;

pub(crate) use array::native_array_bytes;
pub use decimal::native_decimal;
pub use duration::native_duration;
pub use version::native_version;
pub(crate) use version::{dispatch_version_method, version_type_field};

#[cfg(test)]
mod test_support {
    use crate::compiler::eval::EvalContext;
    use crate::contracts::world::World;
    use crate::entities::args::Args;
    use crate::entities::file_id::FileId;
    use crate::entities::font_book::FontBook;
    use crate::entities::source::Source;
    use crate::entities::value::Value;
    use crate::entities::world_types::{
        Bytes, Datetime, FileError, FileResult, Font, Library,
    };
    use std::collections::HashMap;
    use std::num::NonZeroU16;
    use std::sync::Arc;

    pub(super) fn p(items: Vec<Value>) -> Args {
        Args::positional(items)
    }

    pub(super) fn pn(items: Vec<Value>, name: &str, val: Value) -> Args {
        let mut a = Args::positional(items);
        a.named.insert(name.into(), val);
        a
    }

    pub(super) fn ctx() -> EvalContext {
        EvalContext::new()
    }

    pub(super) fn test_file_id() -> FileId {
        FileId::from_raw(NonZeroU16::new(1).unwrap())
    }

    #[derive(Default)]
    pub(super) struct NullWorld {
        library: Library,
        book: FontBook,
        files: HashMap<String, Arc<Vec<u8>>>,
    }

    impl World for NullWorld {
        fn library(&self) -> &Library {
            &self.library
        }
        fn book(&self) -> &FontBook {
            &self.book
        }
        fn main(&self) -> FileId {
            test_file_id()
        }
        fn source(&self, _: FileId) -> FileResult<Source> {
            Err(FileError::NotFound(Default::default()))
        }
        fn file(&self, _: FileId) -> FileResult<Bytes> {
            Err(FileError::NotFound(Default::default()))
        }
        fn font(&self, _: usize) -> Option<Font> {
            None
        }
        fn today(
            &self,
            _: Option<crate::entities::duration::Duration>,
        ) -> Option<Datetime> {
            None
        }
        fn read_bytes(
            &self,
            _current_file: FileId,
            path: &str,
        ) -> Result<Arc<Vec<u8>>, crate::entities::source_result::Message> {
            self.files.get(path).cloned().ok_or_else(|| {
                crate::entities::source_result::Message::external(format!(
                    "ficheiro não encontrado: {}",
                    path
                ))
            })
        }
    }

    pub(super) fn null_world() -> NullWorld {
        NullWorld::default()
    }
}

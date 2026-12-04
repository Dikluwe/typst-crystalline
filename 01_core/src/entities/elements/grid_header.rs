//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/entities/elements/grid_header.md
//! @prompt-hash 08d2bdee
//! @layer L1
//! @updated 2026-06-11
//!
//! `GridHeaderElem` — Lote 5 P320. Cabeçalho de grid (`body` + `repeat`).
//! Contentor de prosa: recurse em map_content E map_text (precedente Heading).

use std::sync::Arc;

use crate::entities::content::Content;
use crate::entities::elements::Element;
use crate::entities::source_result::SourceResult;

/// Cabeçalho de grid (`body` + `repeat`).
#[derive(Debug, Clone, PartialEq, Hash)]
pub struct GridHeaderElem {
    pub body: Content,
    pub repeat: bool,
    /// Header level, at least 1; a new header replaces repeating ones of
    /// equal or higher level.
    pub level: u32,
}

impl Element for GridHeaderElem {
    fn plain_text(&self) -> String {
        self.body.plain_text()
    }

    fn is_empty(&self) -> bool {
        self.body.is_empty()
    }

    fn map_content<F>(&self, transform: &mut F) -> SourceResult<Content>
    where
        F: FnMut(&Content) -> SourceResult<Option<Content>>,
    {
        Ok(Content::GridHeader(Arc::new(GridHeaderElem {
            body: self.body.map_content(transform)?,
            repeat: self.repeat,
            level: self.level,
        })))
    }

    fn map_text<F>(&self, transform: &mut F) -> Content
    where
        F: FnMut(&str) -> String,
    {
        Content::GridHeader(Arc::new(GridHeaderElem {
            body: self.body.map_text(transform),
            repeat: self.repeat,
            level: self.level,
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ex() -> GridHeaderElem {
        GridHeaderElem { body: Content::text("h"), repeat: true, level: 1 }
    }

    #[test]
    fn plain_text_do_body() {
        assert_eq!(ex().plain_text(), "h");
    }

    #[test]
    fn is_empty_delega_ao_body() {
        assert!(!ex().is_empty());
        assert!(
            GridHeaderElem { body: Content::Empty, repeat: false, level: 1 }.is_empty()
        );
    }

    #[test]
    fn map_text_recurse_preserva_repeat() {
        match ex().map_text(&mut |s| s.to_uppercase()) {
            Content::GridHeader(e) => {
                assert_eq!(e.plain_text(), "H");
                assert!(e.repeat);
            }
            _ => panic!("esperado GridHeader"),
        }
    }

    #[test]
    fn igualdade_estrutural() {
        assert_eq!(ex(), ex());
        assert_ne!(
            ex(),
            GridHeaderElem { body: Content::text("h"), repeat: false, level: 1 }
        );
    }
}

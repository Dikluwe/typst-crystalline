//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/entities/elements/link.md
//! @prompt-hash 482754dc
//! @layer L1
//! @updated 2026-06-11
//!
//! `LinkElem` — Lote 3 P318 (família lista/termos). Hiperligação.
//! Contentor de prosa: recurse em map_content E map_text (precedente Heading).

use std::sync::Arc;

use ecow::EcoString;

use crate::entities::content::Content;
use crate::entities::elements::Element;
use crate::entities::label::Label;
use crate::entities::location::Location;
use crate::entities::position::Position;
use crate::entities::source_result::SourceResult;

#[derive(Debug, Clone, PartialEq)]
pub enum LinkDest {
    Url(EcoString),
    Label(Label),
    Position(Position),
    Location(Location),
}

impl std::hash::Hash for LinkDest {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        std::mem::discriminant(self).hash(state);
        match self {
            Self::Url(url) => url.hash(state),
            Self::Label(label) => label.hash(state),
            Self::Position(position) => {
                let bits = |value: f64| if value == 0.0 { 0 } else { value.to_bits() };
                position.page.hash(state);
                bits(position.point.x.val()).hash(state);
                bits(position.point.y.val()).hash(state);
            }
            Self::Location(location) => location.hash(state),
        }
    }
}

impl LinkDest {
    pub fn to_value(&self) -> crate::entities::value::Value {
        use crate::entities::value::Value;
        match self {
            Self::Url(url) => Value::Str(url.clone()),
            Self::Label(label) => Value::Label(label.clone()),
            Self::Position(position) => {
                let length = |pt: crate::entities::layout_types::Pt| {
                    Value::Length(crate::entities::layout_types::Length::pt(pt.0))
                };
                let mut dict = indexmap::IndexMap::default();
                dict.insert("page".into(), Value::Int(position.page.get() as i64));
                dict.insert("x".into(), length(position.point.x));
                dict.insert("y".into(), length(position.point.y));
                Value::Dict(dict)
            }
            Self::Location(location) => Value::Location(*location),
        }
    }
}

/// Hiperligação (`https://...`, `<label>`, posição ou location).
#[derive(Debug, Clone, PartialEq, Hash)]
pub struct LinkElem {
    pub dest: LinkDest,
    pub body: Content,
}

impl Element for LinkElem {
    fn plain_text(&self) -> String {
        // Transparente: o texto plano é o do corpo (content.rs:1637).
        self.body.plain_text()
    }

    fn map_content<F>(&self, transform: &mut F) -> SourceResult<Content>
    where
        F: FnMut(&Content) -> SourceResult<Option<Content>>,
    {
        Ok(Content::Link(Arc::new(LinkElem {
            dest: self.dest.clone(),
            body: self.body.map_content(transform)?,
        })))
    }

    fn map_text<F>(&self, transform: &mut F) -> Content
    where
        F: FnMut(&str) -> String,
    {
        Content::Link(Arc::new(LinkElem {
            dest: self.dest.clone(),
            body: self.body.map_text(transform),
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lk() -> LinkElem {
        LinkElem {
            dest: LinkDest::Url("https://x".into()),
            body: Content::text("texto"),
        }
    }

    #[test]
    fn plain_text_transparente() {
        assert_eq!(lk().plain_text(), "texto");
    }

    #[test]
    fn map_content_preserva_url() {
        let mut f = |_c: &Content| -> SourceResult<Option<Content>> { Ok(None) };
        match lk().map_content(&mut f).unwrap() {
            Content::Link(e) => assert_eq!(e.dest, LinkDest::Url("https://x".into())),
            _ => panic!("esperado Link"),
        }
    }

    #[test]
    fn igualdade_estrutural() {
        assert_eq!(lk(), lk());
        let mut other = lk();
        other.dest = LinkDest::Url("https://y".into());
        assert_ne!(lk(), other);
    }

    #[test]
    fn destinos_internos_distinguem_igualdade_e_hash() {
        use std::hash::{Hash, Hasher};
        let hash = |dest: &LinkDest| {
            let mut state = std::collections::hash_map::DefaultHasher::new();
            dest.hash(&mut state);
            state.finish()
        };
        let label = LinkDest::Label(Label("hey".into()));
        let position = |y: f64| {
            LinkDest::Position(Position {
                page: std::num::NonZeroUsize::new(1).unwrap(),
                point: crate::entities::layout_types::Point {
                    x: crate::entities::layout_types::Pt(10.0),
                    y: crate::entities::layout_types::Pt(y),
                },
            })
        };
        assert_ne!(label, LinkDest::Url("hey".into()));
        assert_eq!(position(20.0), position(20.0));
        assert_eq!(hash(&position(20.0)), hash(&position(20.0)));
        assert_ne!(position(20.0), position(21.0));
        assert_eq!(hash(&position(0.0)), hash(&position(-0.0)));
    }
}

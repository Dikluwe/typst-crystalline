//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/entities/elements/shape.md
//! @prompt-hash 81916867
//! @layer L1
//! @updated 2026-06-11
//!
//! `ShapeElem` — Lote 11 P326 (por largura). `shape(kind, …)` — geometria
//! (rect/ellipse/…). Leaf não-locatável; `map_*` terminais.

use std::sync::Arc;

use crate::entities::content::Content;
use crate::entities::elements::Element;
use crate::entities::geometry::{FillRule, ShapeKind, Stroke};
use crate::entities::paint::Paint;
use crate::entities::source_result::SourceResult;
use crate::entities::value::Value;
use crate::entities::{layout_types::Length, rel::Rel, sides::Sides};
use ecow::EcoString;
use indexmap::IndexMap;

/// Semantic constructor family, independent of rendered geometry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ShapeOrigin {
    Geometry,
    Circle,
    Rect,
    Square,
    Ellipse,
    Line,
    Polygon,
    Curve,
}

/// Unresolved affine endpoints for a source line. Layout resolves each axis.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RelativeLine {
    pub start: [crate::entities::rel::Rel<crate::entities::layout_types::Length>; 2],
    pub end: [crate::entities::rel::Rel<crate::entities::layout_types::Length>; 2],
}

/// Forma geométrica. `width`/`height` em `Value` (resolvidos em layout);
/// `fill`/`stroke` cosméticos.
#[derive(Debug, Clone, PartialEq)]
pub struct ShapeElem {
    pub origin: ShapeOrigin,
    pub kind: ShapeKind,
    pub relative_line: Option<RelativeLine>,
    pub rect_radius: Option<
        crate::entities::corners::Corners<
            crate::entities::rel::Rel<crate::entities::layout_types::Length>,
        >,
    >,
    pub rect_stroke: Option<crate::entities::sides::Sides<Option<Stroke>>>,
    pub width: Option<Box<Value>>,
    pub height: Option<Box<Value>>,
    pub fill: Option<Paint>,
    pub stroke: Option<Stroke>,
    pub fill_rule: FillRule,
    pub(crate) extra: ShapeExtra,
}

/// Espaço em torno do corpo e argumentos lexicais do construtor.
#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct ShapeExtra {
    pub(crate) inset: Sides<Rel<Length>>,
    pub(crate) outset: Sides<Rel<Length>>,
    pub(crate) named: Option<Arc<IndexMap<EcoString, Value, rustc_hash::FxBuildHasher>>>,
    pub(crate) items: Option<Arc<Vec<Value>>>,
    pub(crate) vertices: Option<Arc<Vec<[Rel<Length>; 2]>>>,
}

// `Hash` manual via `Debug` (paridade `content_hash`): `Value` (width/height)
// carrega `f64`; `Color`/`Stroke` idem. Ressalva `-0.0` vs `0.0` aceitável
// (`…Elem` não são chaves de mapa).
impl std::hash::Hash for ShapeElem {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        format!("{self:?}").hash(state);
    }
}

impl Element for ShapeElem {
    fn plain_text(&self) -> String {
        // Geometria sem texto.
        String::new()
    }

    fn map_content<F>(&self, _transform: &mut F) -> SourceResult<Content>
    where
        F: FnMut(&Content) -> SourceResult<Option<Content>>,
    {
        Ok(Content::Shape(Arc::new(self.clone())))
    }

    fn map_text<F>(&self, _transform: &mut F) -> Content
    where
        F: FnMut(&str) -> String,
    {
        Content::Shape(Arc::new(self.clone()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};

    fn ex() -> ShapeElem {
        ShapeElem {
            extra: Default::default(),
            origin: crate::entities::elements::shape::ShapeOrigin::Geometry,
            rect_radius: None,
            rect_stroke: None,
            relative_line: None,
            kind: ShapeKind::Rect,
            width: None,
            height: None,
            fill: None,
            stroke: None,
            fill_rule: FillRule::NonZero,
        }
    }

    #[test]
    fn plain_text_vazio() {
        assert_eq!(ex().plain_text(), "");
    }

    #[test]
    fn is_empty_default_false() {
        assert!(!ex().is_empty());
    }

    #[test]
    fn map_content_terminal() {
        let mut f = |_c: &Content| -> SourceResult<Option<Content>> { Ok(None) };
        assert!(matches!(ex().map_content(&mut f).unwrap(), Content::Shape(_)));
    }

    #[test]
    fn eq_compara_campos() {
        assert_eq!(ex(), ex());
        assert_ne!(
            ex(),
            ShapeElem {
                extra: Default::default(),
                origin: crate::entities::elements::shape::ShapeOrigin::Geometry,
                rect_radius: None,
                rect_stroke: None,
                relative_line: None,
                kind: ShapeKind::Ellipse,
                width: None,
                height: None,
                fill: None,
                stroke: None,
                fill_rule: FillRule::NonZero,
            }
        );
    }

    fn h(e: &ShapeElem) -> u64 {
        let mut s = DefaultHasher::new();
        e.hash(&mut s);
        s.finish()
    }

    #[test]
    fn payload_diferente_produz_hash_diferente() {
        let outro = ShapeElem {
            extra: Default::default(),
            origin: crate::entities::elements::shape::ShapeOrigin::Geometry,
            rect_radius: None,
            rect_stroke: None,
            relative_line: None,
            kind: ShapeKind::Rect,
            width: Some(Box::new(Value::Int(5))),
            height: None,
            fill: None,
            stroke: None,
            fill_rule: FillRule::NonZero,
        };
        assert_ne!(h(&ex()), h(&outro));
    }
}

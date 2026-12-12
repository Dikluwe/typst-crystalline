//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/layout/link.md
//! @prompt-hash 9cfe72ac
//! @layer L1
//! @updated 2026-11-07
//!
//! P422 — Layout de `Content::Link`. Renderiza o body e envolve os itens
//! resultantes em `FrameItem::Link`, preservando o URL como metadado.

#![allow(deprecated)] // P483 — FrameItem::Text fallback path legítimo
use crate::entities::elements::link::LinkElem;
use crate::entities::layout_types::{FrameItem, Point, Pt, Size};

use super::{FontMetrics, ImageSizer, Layouter};

/// Layout de uma hiperligação: renderiza o body e envolve os itens em
/// `FrameItem::Link`. Cor/sublinhado diferidos para `FrameItem::Decoration`.
pub(super) fn layout<M: FontMetrics, S: ImageSizer>(
    layouter: &mut Layouter<M, S>,
    e: &LinkElem,
) {
    use crate::entities::elements::link::LinkDest;
    use crate::entities::layout_types::LinkTarget;
    let target = match &e.dest {
        LinkDest::Url(url) => LinkTarget::Url(url.clone()),
        LinkDest::Label(label) => {
            if let Some(key) = label_error(layouter, label) {
                layouter.layout_errors.push(
                    crate::entities::source_result::SourceDiagnostic::error(
                        layouter.current_source_span,
                        crate::entities::source_result::Message::new(
                            key,
                            vec![crate::entities::source_result::MessageArg::Name(
                                label.0.clone(),
                            )],
                        ),
                    ),
                );
                return;
            }
            LinkTarget::Destination(label.clone())
        }
        LinkDest::Position(position) => LinkTarget::Position(*position),
        LinkDest::Location(location) => LinkTarget::Location(*location),
    };
    layouter.layout_link_capture(&e.body, target, false);
}

fn label_error<M: FontMetrics, S: ImageSizer>(
    layouter: &Layouter<M, S>,
    label: &crate::entities::label::Label,
) -> Option<crate::entities::source_result::MessageKey> {
    use crate::entities::introspector::Introspector;
    use crate::entities::source_result::MessageKey;
    let mut locations: Vec<crate::entities::location::Location> = layouter
        .introspector
        .query_labelled()
        .into_iter()
        .filter(|(name, _)| name == label)
        .map(|(_, location)| location)
        .collect();
    locations.sort_by_key(|location| location.as_u128());
    locations.dedup();
    if locations.len() > 1 {
        return Some(MessageKey::LabelOccursMultiple);
    }
    let missing = locations.is_empty()
        && layouter.prior_label_page(label).is_none()
        && !layouter.exact_runtime_page_store().is_empty();
    missing.then_some(MessageKey::LabelDoesNotExist)
}

/// Calcula a bounding-box acumulada dos `items` para preencher `pos`/`size`
/// do `FrameItem::Link`.  Para texto mede o avanço via `FontMetrics`;
/// para grupos/links aninhados usa os campos já existentes.
pub(super) fn link_bbox<M: FontMetrics>(
    items: &[FrameItem],
    metrics: &M,
) -> (Point, Size) {
    let mut min_x = f64::INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut max_y = f64::NEG_INFINITY;

    let mut expand = |x: f64, y: f64, w: f64, h: f64| {
        min_x = min_x.min(x);
        min_y = min_y.min(y);
        max_x = max_x.max(x + w);
        max_y = max_y.max(y + h);
    };

    for item in items {
        if super::html_frame::is_context_marker(item) {
            continue;
        }
        match item {
            FrameItem::TextSeparator { .. } => {}
            FrameItem::Text { pos, text, style, .. } => {
                let w = metrics.text_width(text.as_str(), style.size, style).0;
                let (ascender, line_height) = metrics.vertical_metrics(style.size, style);
                let asc_pt = ascender.val();
                let h_pt = line_height.val();
                expand(pos.x.0, pos.y.0 - asc_pt, w, h_pt);
            }
            FrameItem::TextShaped { pos, text, style, .. } => {
                let w = metrics.text_width(text.as_str(), style.size, style).0;
                let (ascender, line_height) = metrics.vertical_metrics(style.size, style);
                let asc_pt = ascender.val();
                let h_pt = line_height.val();
                expand(pos.x.0, pos.y.0 - asc_pt, w, h_pt);
            }
            FrameItem::Glyph { pos, x_advance, size, .. } => {
                expand(pos.x.0, pos.y.0, x_advance.0, size.0);
            }
            FrameItem::Shape { pos, width, height, .. } => {
                expand(pos.x.0, pos.y.0, *width, *height);
            }
            FrameItem::Image { pos, width, height, .. } => {
                expand(pos.x.0, pos.y.0, width.0, height.0);
            }
            FrameItem::Line { start, end, thickness, .. } => {
                let x0 = start.x.0.min(end.x.0);
                let y0 = start.y.0.min(end.y.0);
                let x1 = start.x.0.max(end.x.0);
                let y1 = start.y.0.max(end.y.0);
                expand(x0, y0, x1 - x0, (y1 - y0).max(*thickness));
            }
            FrameItem::Group { pos, inner_width, inner_height, .. } => {
                expand(pos.x.0, pos.y.0, *inner_width, *inner_height);
            }
            FrameItem::Link { pos, size, .. } => {
                expand(pos.x.0, pos.y.0, size.width.0, size.height.0);
            }
            FrameItem::TextReplacement { items, .. }
            | FrameItem::Semantic { items, .. } => {
                let (pos, size) = link_bbox(items, metrics);
                expand(pos.x.0, pos.y.0, size.width.0, size.height.0);
            }
        }
    }

    if min_x.is_infinite() {
        return (Point::ZERO, Size { width: Pt(0.0), height: Pt(0.0) });
    }

    (
        Point { x: Pt(min_x), y: Pt(min_y) },
        Size {
            width: Pt(max_x - min_x),
            height: Pt(max_y - min_y),
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compiler::layout::{FixedMetrics, Layouter};
    use crate::entities::content::Content;
    use crate::entities::elements::link::LinkElem;
    use crate::entities::image_sizer::NullImageSizer;
    use crate::entities::introspector::{Introspector, TagIntrospector};
    use crate::entities::layout_types::{FrameItem, Pt, Size, TextStyle};
    use comemo::Track;
    use std::sync::Arc;

    struct WidthContract;
    impl FontMetrics for WidthContract {
        fn advance(&self, _: &str, _: Pt, _: &TextStyle) -> Pt {
            Pt(77.0)
        }
        fn text_width(&self, _: &str, _: Pt, _: &TextStyle) -> Pt {
            Pt(19.0)
        }
        fn vertical_metrics(&self, _: Pt, _: &TextStyle) -> (Pt, Pt) {
            (Pt(8.0), Pt(12.0))
        }
        fn cap_height(&self, _: Pt, _: &TextStyle) -> Pt {
            Pt(8.0)
        }
        fn text_edges(&self, _: Pt, _: &TextStyle) -> (Pt, Pt) {
            (Pt(8.0), Pt(2.0))
        }
    }
    struct DefaultWidth(Option<Pt>);
    impl FontMetrics for DefaultWidth {
        fn advance(&self, _: &str, _: Pt, _: &TextStyle) -> Pt {
            Pt(77.0)
        }
        fn advance_shaped(&self, _: &str, _: Pt, _: &TextStyle) -> Option<Pt> {
            self.0
        }
        fn vertical_metrics(&self, _: Pt, _: &TextStyle) -> (Pt, Pt) {
            (Pt(8.0), Pt(12.0))
        }
        fn cap_height(&self, _: Pt, _: &TextStyle) -> Pt {
            Pt(8.0)
        }
        fn text_edges(&self, _: Pt, _: &TextStyle) -> (Pt, Pt) {
            (Pt(8.0), Pt(2.0))
        }
    }
    fn width_carrier(shaped: bool, style: TextStyle) -> FrameItem {
        let pos = Point { x: Pt(10.0), y: Pt(20.0) };
        if shaped {
            FrameItem::TextShaped {
                pos,
                text: "ABC".into(),
                style,
                bidi: None,
                glyphs: vec![].into(),
                units_per_em: 1000,
                font: None,
            }
        } else {
            FrameItem::Text { pos, text: "ABC".into(), style, bidi: None }
        }
    }
    #[test]
    fn authoritative_width_dispatch_preserves_override_for_both_carriers() {
        for shaped in [false, true] {
            let (pos, size) = link_bbox(
                &[width_carrier(shaped, TextStyle::regular(Pt(10.0)))],
                &WidthContract,
            );
            assert_eq!(
                (pos.x.0, pos.y.0, size.width.0, size.height.0),
                (10.0, 12.0, 19.0, 12.0),
                "link bounds must honor the injected text_width contract, carrier shaped={shaped}"
            );
        }
    }
    #[test]
    fn authoritative_width_default_keeps_shaping_tracking_and_fallback() {
        for shaped in [false, true] {
            let mut style = TextStyle::regular(Pt(10.0));
            style.tracking = Some(crate::entities::layout_types::Length::pt(2.0));
            for (advance, expected) in
                [(Some(Pt(7.0)), 11.0), (Some(Pt(0.0)), 4.0), (None, 81.0)]
            {
                let (_, size) = link_bbox(
                    &[width_carrier(shaped, style.clone())],
                    &DefaultWidth(advance),
                );
                assert_eq!(
                    size.width.0, expected,
                    "link bounds must use shaped width and tracking, retaining fallback"
                );
            }
        }
    }

    #[test]
    fn text_link_bbox_uses_total_line_height_without_adding_ascender() {
        let item = FrameItem::Text {
            pos: Point { x: Pt(10.0), y: Pt(20.0) },
            text: "AB".into(),
            style: TextStyle::regular(Pt(10.0)),
            bidi: None,
        };
        let (pos, size) = link_bbox(&[item], &FixedMetrics);
        assert_eq!(
            (pos.x.0, pos.y.0, size.width.0, size.height.0),
            (10.0, 12.0, 12.0, 12.0)
        );
    }

    #[test]
    fn shaped_link_bbox_uses_total_line_height_without_adding_ascender() {
        let item = FrameItem::TextShaped {
            pos: Point { x: Pt(10.0), y: Pt(20.0) },
            text: "AB".into(),
            style: TextStyle::regular(Pt(10.0)),
            bidi: None,
            glyphs: vec![].into(),
            units_per_em: 1000,
            font: None,
        };
        let (pos, size) = link_bbox(&[item], &FixedMetrics);
        assert_eq!(
            (pos.x.0, pos.y.0, size.width.0, size.height.0),
            (10.0, 12.0, 12.0, 12.0)
        );
    }

    #[test]
    fn p422_frame_item_link_construcao() {
        use crate::entities::layout_types::LinkTarget;
        let item = FrameItem::Link {
            target: LinkTarget::Url("https://x".into()),
            items: vec![FrameItem::Text {
                pos: crate::entities::layout_types::Point { x: Pt(0.0), y: Pt(0.0) },
                text: "x".into(),
                style: TextStyle::default(),
                bidi: None,
            }],
            pos: Point::ZERO,
            size: Size { width: Pt(0.0), height: Pt(0.0) },
        };
        if let FrameItem::Link { target: LinkTarget::Url(url), .. } = item {
            assert_eq!(url.as_str(), "https://x");
        } else {
            panic!("esperado Link");
        }
    }

    fn internal_link_layout(
        dest: crate::entities::elements::link::LinkDest,
        registered: &[u128],
    ) -> crate::entities::layout_types::PagedDocument {
        let mut intr = TagIntrospector::empty();
        for raw in registered {
            intr.labels.add(
                crate::entities::label::Label("hey".into()),
                crate::entities::location::Location::from_raw(*raw),
            );
        }
        let intr_dyn: &dyn Introspector = &intr;
        let mut layouter =
            Layouter::new(FixedMetrics, NullImageSizer, 12.0, intr_dyn.track());
        layout(&mut layouter, &LinkElem { dest, body: Content::text("Go") });
        layouter.finish()
    }

    #[test]
    fn internal_link_destinations_reach_their_link_targets() {
        use crate::entities::elements::link::LinkDest;
        use crate::entities::layout_types::LinkTarget;
        let label = crate::entities::label::Label("hey".into());
        let location = crate::entities::location::Location::from_raw(0x77);
        let position = crate::entities::position::Position {
            page: std::num::NonZeroUsize::new(1).unwrap(),
            point: Point { x: Pt(10.0), y: Pt(20.0) },
        };
        for (dest, expected) in [
            (LinkDest::Label(label.clone()), LinkTarget::Destination(label)),
            (LinkDest::Location(location), LinkTarget::Location(location)),
            (LinkDest::Position(position), LinkTarget::Position(position)),
        ] {
            let doc = internal_link_layout(dest, &[0x10, 0x10]);
            assert!(doc.layout_errors.is_empty(), "{:?}", doc.layout_errors);
            match &doc.pages[0].items[0] {
                FrameItem::Link { target, .. } => assert_eq!(target, &expected),
                other => panic!("expected a link, got {other:?}"),
            }
        }
    }

    #[test]
    fn link_to_a_duplicated_label_is_an_error() {
        let doc = internal_link_layout(
            crate::entities::elements::link::LinkDest::Label(
                crate::entities::label::Label("hey".into()),
            ),
            &[0x10, 0x11],
        );
        assert_eq!(doc.layout_errors.len(), 1);
        assert_eq!(doc.layout_errors[0].described(), "LabelOccursMultiple(hey)");
    }

    #[test]
    fn p424_layout_link_tem_bbox_positiva() {
        let intr = TagIntrospector::empty();
        let intr_dyn: &dyn Introspector = &intr;
        let mut layouter =
            Layouter::new(FixedMetrics, NullImageSizer, 12.0, intr_dyn.track());
        let elem = LinkElem {
            dest: crate::entities::elements::link::LinkDest::Url(
                "https://example.com".into(),
            ),
            body: Content::text("Clique"),
        };
        layout(&mut layouter, &elem);
        let doc = layouter.finish();
        if let FrameItem::Link { pos, size, .. } = &doc.pages[0].items[0] {
            assert!(size.width.0 > 0.0, "link deve ter largura positiva");
            assert!(size.height.0 > 0.0, "link deve ter altura positiva");
            assert!(pos.x.0 >= 0.0, "link x deve ser não-negativo");
            assert!(pos.y.0 >= 0.0, "link y deve ser não-negativo");
        } else {
            panic!("esperado FrameItem::Link");
        }
    }

    #[test]
    fn p422_layout_link_body_texto() {
        let intr = TagIntrospector::empty();
        let intr_dyn: &dyn Introspector = &intr;
        let mut layouter =
            Layouter::new(FixedMetrics, NullImageSizer, 12.0, intr_dyn.track());
        let elem = LinkElem {
            dest: crate::entities::elements::link::LinkDest::Url(
                "https://example.com".into(),
            ),
            body: Content::text("Clique"),
        };
        layout(&mut layouter, &elem);
        let doc = layouter.finish();
        // O documento final publica o fragmento clicável com o conteúdo íntegro.
        assert_eq!(doc.pages[0].items.len(), 1);
        assert!(
            matches!(doc.pages[0].items[0], FrameItem::Link { .. }),
            "esperado FrameItem::Link"
        );
    }

    #[test]
    fn p422_layout_link_body_formatado() {
        let intr = TagIntrospector::empty();
        let intr_dyn: &dyn Introspector = &intr;
        let mut layouter =
            Layouter::new(FixedMetrics, NullImageSizer, 12.0, intr_dyn.track());
        let elem = LinkElem {
            dest: crate::entities::elements::link::LinkDest::Url(
                "https://example.com".into(),
            ),
            body: Content::Sequence(Arc::from(vec![
                Content::text("A "),
                Content::text("B"),
            ])),
        };
        layout(&mut layouter, &elem);
        let doc = layouter.finish();
        assert_eq!(doc.pages[0].items.len(), 1);
        if let FrameItem::Link { items, .. } = &doc.pages[0].items[0] {
            assert!(!items.is_empty(), "body formatado deve produzir items");
        } else {
            panic!("esperado FrameItem::Link");
        }
    }
}

#[cfg(test)]
mod fragment_regressions {
    use super::*;
    use crate::compiler::layout::FixedMetrics;
    use crate::entities::{
        content::Content,
        corners::Corners,
        elements::{boxed::BoxedElem, columns::ColumnsElem, linebreak::LinebreakElem},
        image_sizer::NullImageSizer,
        introspector::{Introspector, TagIntrospector},
        label::Label,
        layout_types::{
            Length, LinkTarget, PageMarginSpec, PageMargins, PagedDocument,
            TransformMatrix,
        },
        sides::Sides,
    };
    use comemo::Track;
    use std::sync::Arc;

    fn url(body: Content) -> Content {
        Content::Link(Arc::new(LinkElem {
            dest: crate::entities::elements::link::LinkDest::Url(
                "https://outer.example".into(),
            ),
            body,
        }))
    }
    fn br() -> Content {
        Content::Linebreak(Arc::new(LinebreakElem {
            justify: false,
            justify_explicit: false,
        }))
    }
    fn lines() -> Content {
        Content::sequence(vec![
            Content::text("ONE"),
            br(),
            Content::text("TWO"),
            br(),
            Content::text("THREE"),
            br(),
            Content::text("FOUR"),
        ])
    }
    fn render_with(
        width: f64,
        height: f64,
        f: impl FnOnce(&mut Layouter<'_, FixedMetrics, NullImageSizer>),
    ) -> PagedDocument {
        let intr = TagIntrospector::empty();
        let mut l = Layouter::new(
            FixedMetrics,
            NullImageSizer,
            12.0,
            (&intr as &dyn Introspector).track(),
        );
        l.page_config.width = width;
        l.page_config.height = height;
        l.page_config.margin = PageMargins::uniform(10.0);
        l.page_config.margin_spec = PageMarginSpec::uniform(10.0);
        l.regions.current.width = width;
        l.regions.current.height = height;
        l.regions.current.cursor_x = Pt(10.0);
        l.regions.current.line_start_x = Pt(10.0);
        l.regions.current.cursor_y = Pt(10.0);
        f(&mut l);
        l.finish()
    }
    fn render(body: Content, width: f64, height: f64) -> PagedDocument {
        render_with(width, height, |l| l.layout_content(&body))
    }
    #[derive(Debug, PartialEq)]
    struct Ink {
        page: usize,
        text: String,
        x: f64,
        y: f64,
        target: Option<String>,
    }
    fn inspect(
        items: &[FrameItem],
        page: usize,
        m: TransformMatrix,
        target: Option<String>,
        out: &mut Vec<Ink>,
    ) {
        for item in items {
            match item {
                FrameItem::Text { pos, text, .. }
                | FrameItem::TextShaped { pos, text, .. } => {
                    let (x, y) = m.apply(pos.x.0, pos.y.0);
                    out.push(Ink {
                        page,
                        text: text.to_string(),
                        x,
                        y,
                        target: target.clone(),
                    });
                }
                FrameItem::Group { pos, matrix, items, .. } => inspect(
                    items,
                    page,
                    m.concat(&TransformMatrix::translate(pos.x.0, pos.y.0))
                        .concat(matrix),
                    target.clone(),
                    out,
                ),
                FrameItem::Link { target: t, items, pos, size } => {
                    assert!(pos.x.0.is_finite() && pos.y.0.is_finite());
                    assert!(size.width.0 >= 0.0 && size.height.0 >= 0.0);
                    let name = match t {
                        LinkTarget::Url(u) => u.to_string(),
                        LinkTarget::Destination(l) => format!("label:{}", l.0),
                        LinkTarget::Position(p) => format!("page:{}", p.page),
                        LinkTarget::Location(l) => format!("location:{l:?}"),
                    };
                    inspect(items, page, m, Some(name), out);
                }
                FrameItem::Semantic { alt, items, .. } => {
                    assert!(
                        !alt.as_deref().is_some_and(|s| s.starts_with("\0tekt-link:")),
                        "private boundary leaked"
                    );
                    inspect(items, page, m, target.clone(), out);
                }
                FrameItem::TextReplacement { items, .. } => {
                    inspect(items, page, m, target.clone(), out)
                }
                FrameItem::TextSeparator { .. }
                | FrameItem::Glyph { .. }
                | FrameItem::Line { .. }
                | FrameItem::Shape { .. }
                | FrameItem::Image { .. } => {}
            }
        }
    }
    fn ink(doc: &PagedDocument) -> Vec<Ink> {
        let mut v = vec![];
        for (i, p) in doc.pages.iter().enumerate() {
            inspect(&p.items, i + 1, TransformMatrix::identity(), None, &mut v);
        }
        v
    }
    fn same_geometry(a: &PagedDocument, b: &PagedDocument) {
        assert_eq!(a.pages.len(), b.pages.len());
        let mut x = ink(a);
        let mut y = ink(b);
        for p in &mut x {
            p.target = None;
        }
        for p in &mut y {
            p.target = None;
        }
        assert_eq!(x, y, "link must not alter content order/geometry");
    }
    #[test]
    fn fragment_link_admission_on_next_page_keeps_prefix_outside() {
        let make = |linked| {
            render_with(100.0, 40.0, |l| {
                l.layout_content(&Content::text("PREFIX"));
                l.flush_line();
                l.layout_content(&if linked {
                    url(Content::text("BODY"))
                } else {
                    Content::text("BODY")
                });
            })
        };
        let plain = make(false);
        let linked = make(true);
        same_geometry(&plain, &linked);
        let items = ink(&linked);
        assert_eq!(items[0].target, None);
        assert_eq!(items[1].target.as_deref(), Some("https://outer.example"));
        assert_eq!(items[1].page, 2);
    }
    #[test]
    fn fragment_link_wrap_preserves_external_prefix_and_suffix() {
        let body = Content::text("ALFA BETA GAMA DELTA");
        let make = |body| {
            Content::sequence(vec![Content::text("P "), body, Content::text(" Q")])
        };
        let plain = render(make(body.clone()), 70.0, 130.0);
        let linked = render(make(url(body)), 70.0, 130.0);
        same_geometry(&plain, &linked);
        for i in ink(&linked) {
            let expected = if i.text.trim() == "P" || i.text.trim() == "Q" {
                None
            } else {
                Some("https://outer.example")
            };
            assert_eq!(i.target.as_deref(), expected, "{}", i.text);
        }
    }
    #[test]
    fn fragment_link_forced_lines_remain_on_their_pages() {
        let plain = render(lines(), 90.0, 50.0);
        let linked = render(url(lines()), 90.0, 50.0);
        same_geometry(&plain, &linked);
        assert!(linked.pages.len() > 1);
        assert!(ink(&linked)
            .iter()
            .all(|i| i.target.as_deref() == Some("https://outer.example")));
    }
    #[test]
    fn fragment_link_rich_box_preserves_local_coordinates() {
        let body = Content::Boxed(Arc::new(BoxedElem {
            extra: Default::default(),
            body: lines(),
            width: Some(Length::pt(60.0)),
            width_fraction: None,
            height: None,
            inset: Sides::uniform(Length::pt(2.0)),
            baseline: Length::pt(0.0),
            outset: Sides::uniform(Length::pt(0.0)),
            radius: Corners::uniform(Length::pt(0.0)),
            clip: false,
            fill: None,
            stroke: None,
        }));
        let plain = render(body.clone(), 140.0, 160.0);
        let linked = render(url(body), 140.0, 160.0);
        same_geometry(&plain, &linked);
        assert!(ink(&linked).iter().all(|i| i.target.is_some()));
    }
    #[test]
    fn link_nominal_box_hit_area_uses_frame_top_and_size() {
        let body = Content::Boxed(Arc::new(BoxedElem {
            extra: Default::default(),
            body: Content::text("AB"),
            width: Some(Length::pt(60.0)),
            width_fraction: None,
            height: Some(Length::pt(16.0)),
            inset: Sides::uniform(Length::ZERO),
            baseline: Length::ZERO,
            outset: Sides::uniform(Length::ZERO),
            radius: Corners::uniform(Length::ZERO),
            clip: false,
            fill: None,
            stroke: None,
        }));
        let plain = render(body.clone(), 140.0, 100.0);
        let linked = render(url(body), 140.0, 100.0);
        same_geometry(&plain, &linked);
        let [FrameItem::Link { target, pos, size, items }] =
            linked.pages[0].items.as_slice()
        else {
            panic!("one nominal Box must retain one target and its complete body");
        };
        assert!(
            matches!(target, LinkTarget::Url(uri) if uri.as_str() == "https://outer.example")
        );
        assert_eq!(
            (pos.x.0, pos.y.0, size.width.0, size.height.0),
            (10.0, 10.0, 60.0, 16.0)
        );
        assert!(items.iter().any(|item| matches!(item, FrameItem::Group { inner_width, inner_height, .. } if *inner_width == 60.0 && *inner_height == 16.0)));
        assert_eq!(
            ink(&linked).iter().map(|item| item.text.as_str()).collect::<String>(),
            "AB"
        );
    }

    #[test]
    fn fragment_link_columns_keep_each_fragment_in_its_region() {
        let body = Content::Columns(Arc::new(ColumnsElem {
            count: 2,
            gutter: Some(Length::pt(6.0)),
            body: Content::text(
                "ONE TWO THREE FOUR FIVE SIX SEVEN EIGHT NINE TEN ELEVEN TWELVE",
            ),
            page_columns: true,
            balanced: false,
            separator: None,
        }));
        let plain = render(body.clone(), 140.0, 65.0);
        let linked = render(url(body), 140.0, 65.0);
        same_geometry(&plain, &linked);
        assert!(ink(&linked).iter().all(|i| i.target.is_some()));
    }
    #[test]
    fn fragment_internal_destination_crosses_pages_without_collecting_neighbors() {
        let plain = render_with(100.0, 50.0, |l| {
            l.layout_content(&Content::text("P"));
            l.layout_content(&lines());
            l.layout_content(&Content::text("Q"));
        });
        let linked = render_with(100.0, 50.0, |l| {
            l.layout_content(&Content::text("P"));
            super::super::outline::layout_destination_link(
                l,
                &lines(),
                crate::entities::layout_types::LinkTarget::Destination(Label(
                    "target".into(),
                )),
            );
            l.layout_content(&Content::text("Q"));
        });
        same_geometry(&plain, &linked);
        for i in ink(&linked) {
            assert_eq!(
                i.target.as_deref(),
                if i.text == "P" || i.text == "Q" { None } else { Some("label:target") }
            );
        }
    }
    #[test]
    fn fragment_link_empty_body_keeps_auto_geometry_empty() {
        let plain = render(Content::Empty, 100.0, 100.0);
        let linked = render(url(Content::Empty), 100.0, 100.0);
        same_geometry(&plain, &linked);
        assert!(
            linked.pages[0]
                .items
                .iter()
                .all(|i| !matches!(i, FrameItem::Link { .. })),
            "empty body has no clickable area"
        );
    }
    #[test]
    fn fragment_link_nested_target_and_external_suffix_stay_distinct() {
        let inner = Content::Link(Arc::new(LinkElem {
            dest: crate::entities::elements::link::LinkDest::Url(
                "https://inner.example".into(),
            ),
            body: Content::text("INNER"),
        }));
        let body = Content::sequence(vec![
            Content::text("OUTER "),
            inner,
            Content::text(" END"),
        ]);
        let plain = render(
            Content::sequence(vec![body.clone(), Content::text(" SUFFIX")]),
            160.0,
            100.0,
        );
        let linked = render(
            Content::sequence(vec![url(body), Content::text(" SUFFIX")]),
            160.0,
            100.0,
        );
        same_geometry(&plain, &linked);
        for i in ink(&linked) {
            let t = match i.text.trim() {
                "INNER" => Some("https://inner.example"),
                "SUFFIX" => None,
                _ => Some("https://outer.example"),
            };
            assert_eq!(i.target.as_deref(), t, "{}", i.text);
        }
    }
    #[test]
    fn fragment_link_checkpoint_discards_aborted_destination() {
        let doc = render_with(120.0, 100.0, |l| {
            l.layout_content(&Content::text("P "));
            let checkpoint = l.capture_flow_suffix_checkpoint();
            l.layout_content(&Content::Link(Arc::new(LinkElem {
                dest: crate::entities::elements::link::LinkDest::Url(
                    "https://aborted.example".into(),
                ),
                body: Content::text("ABORT"),
            })));
            l.restore_flow_suffix_checkpoint(checkpoint);
            l.layout_content(&url(Content::text("KEEP")));
        });
        let data = ink(&doc);
        assert_eq!(data.iter().map(|i| i.text.as_str()).collect::<String>(), "PKEEP");
        assert_eq!(data[0].target, None);
        assert_eq!(data[1].target.as_deref(), Some("https://outer.example"));
    }
    fn float_text(text: &str) -> Content {
        use crate::entities::{
            elements::place::PlaceElem,
            layout_types::{Align2D, HAlign, PlaceScope, VAlign},
        };
        Content::Place(Arc::new(PlaceElem {
            given: 0,
            alignment: Align2D { h: Some(HAlign::Left), v: Some(VAlign::Top) },
            dx: 0.0,
            dy: 0.0,
            scope: PlaceScope::Parent,
            float: true,
            clearance: Some(Length::pt(0.0)),
            body: Content::text(text),
        }))
    }
    #[test]
    fn fragment_link_deferred_float_retains_its_lexical_target() {
        let plain = render(
            Content::sequence(vec![float_text("FLOAT"), Content::text("BODY")]),
            120.0,
            100.0,
        );
        let linked = render(
            Content::sequence(vec![url(float_text("FLOAT")), Content::text("BODY")]),
            120.0,
            100.0,
        );
        same_geometry(&plain, &linked);
        for i in ink(&linked) {
            assert_eq!(
                i.target.as_deref(),
                if i.text == "FLOAT" { Some("https://outer.example") } else { None }
            );
        }
    }
    #[test]
    fn fragment_link_unrelated_pending_float_does_not_inherit_active_target() {
        let plain =
            render(Content::sequence(vec![float_text("FLOAT"), lines()]), 120.0, 50.0);
        let linked = render(
            Content::sequence(vec![float_text("FLOAT"), url(lines())]),
            120.0,
            50.0,
        );
        same_geometry(&plain, &linked);
        for i in ink(&linked) {
            assert_eq!(
                i.target.as_deref(),
                if i.text == "FLOAT" { None } else { Some("https://outer.example") }
            );
        }
    }
    #[test]
    fn fragment_link_page_layers_do_not_inherit_main_flow_target() {
        let doc = render_with(120.0, 50.0, |l| {
            l.page_config.background = Some(Content::text("BG"));
            l.page_config.foreground = Some(Content::Link(Arc::new(LinkElem {
                dest: crate::entities::elements::link::LinkDest::Url(
                    "https://canvas.example".into(),
                ),
                body: Content::text("FG"),
            })));
            l.page_config.footer = crate::entities::page_running::PageMarginal::Content(
                Arc::new(Content::text("FOOT")),
            );
            l.layout_content(&url(lines()));
        });
        assert!(doc.pages.len() > 1);
        for (i, page) in doc.pages.iter().enumerate() {
            let mut data = vec![];
            inspect(
                &page.background,
                i + 1,
                TransformMatrix::identity(),
                None,
                &mut data,
            );
            inspect(
                &page.foreground,
                i + 1,
                TransformMatrix::identity(),
                None,
                &mut data,
            );
            for item in data {
                assert_eq!(
                    item.target.as_deref(),
                    if item.text == "FG" { Some("https://canvas.example") } else { None },
                    "{}",
                    item.text
                );
            }
        }
    }
}

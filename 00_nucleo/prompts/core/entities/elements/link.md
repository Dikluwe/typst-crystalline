# Prompt L0 — `entities/elements/link` — `LinkElem`
Hash do Código: de112536

**Layer:** L1
**Exclusive consumer:** `01_core/src/entities/elements/link.rs`
**Trait owner:** `00_nucleo/prompts/core/entities/elements/mod.md`

## Evidence before specification

The archived extraction record preserves the original source observations: `content.rs:1637`, `content.rs:1820`, `content.rs:2070`, `content.rs:2444`.
These are historical anchors, not a fresh current-pin parity measurement.

## Data contract

```rust
#[derive(Debug, Clone, PartialEq, Hash)]
pub struct LinkElem {
    pub url:  EcoString,
    pub body: Content,
}
```

## Behavior and acceptance

Preserve `Content::Link(Arc<LinkElem>)` and
`Content::link(url: impl Into<EcoString>, body: Content)`. PartialEq compares
url and body; preserve Debug/Clone/Hash. Plain text delegates to body but
is_empty remains false. Both maps recurse into body and preserve url.
Field/kind/payload default to None; non-locatable.

## Rendering boundary and pending scope

Keep LinkElem a pure url/body struct. Under ADR-0107/0109 the free function
layout_link belongs to `00_nucleo/prompts/core/compiler/layout/link.md`.
The layout result uses FrameItem::Link { url, items }, owned by
`00_nucleo/prompts/core/entities/layout_types.md`, retaining URL metadata and
rendered body. Verify that integration alongside body text/maps and equality.
The original rendering scope excluded blue/underlined text (dependent on
FrameItem::Decoration infrastructure), PDF URI annotations, internal labels/
inter-page links, and renderer-specific hover tooltips. Those are historical
scope boundaries requiring reconciliation with their current owners; this
cleanup neither certifies them complete nor revokes the existing exclusions.

## Historical record

The original specification and its construction chronology are preserved in
`lab/history/prompt-consolidation-2026-10-18/records/00_nucleo/prompts/core/entities/elements/link.md`. Historical observations are not a new parity certification.

## Internal link destination parity (2026-12-07)

Measurement and the full owner list are recorded in `00_nucleo/prompts/core/compiler/stdlib/structural/markup.md` (same section). Vanilla's link destination is a URL, a label, a paged position or a location (`lab/typst-original/crates/typst-library/src/model/link.rs:261–264`, `:332–339`); at base `LinkElem` held only `url: EcoString` (`01_core/src/entities/elements/link.rs:20–23` at base). What must hold: `LinkElem { dest: LinkDest, body: Content }` with `LinkDest::{Url(EcoString), Label(Label), Position(Position), Location(Location)}`; `Content::link(url, body)` builds a URL destination. `LinkDest` derives Debug/Clone/PartialEq; its Hash covers the variant and payload, hashing a position's coordinates by their bits with both zeros equal. `LinkDest::to_value` gives the language value of `dest`: a string, a label, a `(page:, x:, y:)` dictionary with lengths in points, or a location. Maps preserve `dest`. This replaces “PartialEq compares url and body” and “Both maps recurse into body and preserve url” with the same statements for `dest`, and the data contract's `url: EcoString` field with `dest: LinkDest`. RED-first test: `destinos_internos_distinguem_igualdade_e_hash` (does not compile against the base element).

Provenance: base commit `1932bf904033b238808912cdd03d05317cb19aef` (clean tree), base release binary SHA-256 `ae579e09fc067a0774443e96bcfe07e51bef6f46c37bc7ca34165cf57cd7104e`; after: uncommitted working tree of this package; pinned vanilla `a6dcd82927b2a44bb089bc9151e29566e84e7d5a`.

Approved on 2026-12-07 (“Sim, continuar”): vanilla-parity correction of internal link destinations without a pipeline phase change.

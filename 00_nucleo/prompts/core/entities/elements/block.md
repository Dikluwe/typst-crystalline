# Prompt L0 — `entities/elements/block` — `BlockElem`
Hash do Código: c0e9a5d7

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/content/map-content-change.toml sha256:6343f553bd5f842f83190bd6533a9a9642118a34214550d8289c9daaba219043
- 00_nucleo/prompts/_nuclei/set/declared-properties.toml sha256:f6c29c882bcf71b8a9c01b5821c5de90850ae02f92c81cc18162cdfd6299a5db

**Layer:** L1
**Exclusive consumer:** `01_core/src/entities/elements/block.rs`
**Architecture:** ADR-0105 model D, nonlocatable container, related to Boxed.

## Evidence before relative/fractional dimensions

Historical compiler/stdlib/layout.rs:861-874 reduced Ratio to Length::ZERO;
native_block:1535-1539 used it for height. In two profiles, After appeared
upstream page1/yMin7.404 and local page0/yMin42.230; lone/control matched within
each product, isolating lost height rather than cardinality/metadata.
Upstream container.rs:257-284,474-505 retains relative height as Sizing.
The relative-height slice explicitly deferred relative width/fractional height.
The subsequent measurement found upstream width Smart<Rel<Length>> and height
Sizing::{Auto,Rel,Fr}; local Option<Length> width and Option<Rel<Length>> height
could not carry both percentages and fractions.

## Carrier and preservation contract

The final listed carrier is:

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct BlockElem {
    pub body:      Content,
    pub width:     Option<Rel<Length>>,
    pub height:    Option<BlockHeight>,
    pub inset:     Sides<Length>,
    pub breakable: bool,
    pub outset:    Sides<Length>,
    pub radius:    Corners<Length>,
    pub clip:      bool,
    pub fill:      Option<Color>,
    pub stroke:    Option<Stroke>,
    pub spacing:   Option<Length>,
    pub above:     Option<Length>,
    pub below:     Option<Length>,
    pub sticky:    bool,
}
```

BlockHeight is Relative(Rel<Length>) or Fractional(f64). None means auto;
absolute relative lengths have rel0, pure percentages abs0, mixed values keep
both. Construction boundaries reject negative/nonfinite fractional weights.
Equality/hash distinguish variant/payload. Never encode percentages or fr
through em,NaN,infinity,sign or another sentinel.

The original relative-height stage had Option<Rel<Length>> and explicitly
excluded fr; the later proposed schema above supersedes that type only within
its approved scope. The archive does not provide an explicit public-gate
receipt for that later proposal. Preserve its full requirements and approval
provenance gap; implementation or later reuse alone is not ratification.
Its finite-region/direct-Sequence distribution was explicitly incomplete:
transparent wrappers,columns,multiregion were assigned a separate follow-up
(original P1375), otherwise Unknown with no acceptance credit.

Content::Block holds Arc. Existing Content::block(body,width,height,inset,
breakable) covers only five fields and defaults outset/radius/clip/fill/stroke/
spacing/above/below/sticky. Full-field reconstruction uses Arc::new(BlockElem)
and preserves every field, not the narrow convenience constructor.

plain_text and is_empty delegate to body. Both maps recurse only into body,
preserving the other 13 fields. get_field/kind/payload retain defaults;
introspection descends into body without a Block payload. PartialEq compares
all 14 fields. The original manual Hash uses Debug because of floating fields
and explicitly warns about -0/+0 mismatch. Retain this unresolved hash/equality
caveat rather than silently endorsing a new canonical algorithm.

## Acceptance and limits

Preserve absolute/percentage/mixed values through both maps/equality/hash and
all full-field reconstructions. Keep nonlocatability and current text/emptiness.
Dimension changes are public ADR-0127 gates; this cleanup neither adds API nor
claims the finite-region slice closes wrappers/columns/multiregion.

## Container reuse without replacement

Evidence before specification:
`lab/results/construction/diagnostics/content-container-reuse-2026-10-10/before.json.gz`
records HEAD, working tree, UTC, complete sources, owners, and release.
`01_core/src/entities/elements/block.rs:65` preserves traversal but materializes the element even when
descendants do not change. `01_core/src/entities/content/traversal.rs:111–192`
unconditionally wraps results from these owners in Some. This is mechanical
cost; language behavior and element semantic identity remain preserved.
Refutable inference: propagating explicit absence of change reduces allocations
and temporary retention. Probes and timing controls may refute that gain.

Internal refinement under ADR-0127: provide only a crate-private
map_content_if_changed helper for elements already owned by this consumer.
Return None only when no actually visited child was replaced; childless
terminals return None. Transform children once in the existing map_content
order and stop at the first error. A callback Some, even containing equal
content, always means change. Preserve every field, value, explicit presence,
omitted/none/present slot, flag, span, and metadata item. Do not use equality,
hash, or address as a certificate. Allocate vectors/rows only after the first
changed child/row; unchanged siblings retain shared content. Public signatures
and trait methods remain unchanged, with internal adaptation to this proof;
map_content_pre and map_text retain their previous contracts. This refinement
does not expand any ratification of historically proposed contracts.

Specific logic remains with this owner; Content's exhaustive match only
delegates statically. No vtable, new enum/fields, global state, I/O, or new
phase. Acceptance requires RED→GREEN for reuse, order, errors, equal-value
replacement, optional fields/slots, and metadata; core suite, builds and lint;
text/morphology/render/query qualification against the previous release and
pinned vanilla; and paired allocation/timing measurements with provenance.
Do not infer a universal improvement from isolated cases.

The shared proof of absence of change follows the pinned nucleus claims.
This prompt and its sole consumer still own the algorithm, transformed fields,
visit order, and their specific preservation obligations.

## Historical record

`lab/history/prompt-consolidation-2026-10-18/records/00_nucleo/prompts/core/entities/elements/block.md` preserves the original evidence and chronology.

## Declared set properties

Approved on 2026-11-24 (“Aprovo A–F”): `00_nucleo/diagnostics/set-contract-package-2026-11-24.pt-BR.md`.
Add one crate-private record of omitted properties, zero meaning that every property
counts as supplied. It takes part in equality, hash and observation and has no getter.
The public constructor functions build it; literals outside the crate use them.

## Approved shapes package

Approved on 2026-11-24 (“Aprovo A–F”): `00_nucleo/diagnostics/shapes-package-2026-11-24.pt-BR.md`.
Add one crate-private optional outline shape. A Block with an outline is the language's
rect, square, circle or ellipse with a body: identity, fields, representation and
selectors report that element, never block. Expose its public element name.


## Value-cast parity (2026-12-04)

**Measurement.** Base `01_core/src/entities/elements/block.rs:60` stored `fill: Option<Color>`, so gradients and tilings could not be represented. Vanilla `lab/typst-original/crates/typst-library/src/layout/container.rs:302`.

Provenance: base commit `9191afc6d`; probes compiled with the pinned vanilla `lab/typst-original/target/release/typst` and the baseline crystalline binary `/dev/shm/pkgA/typst-base`, as listed in `/dev/shm/pkgA/sections.tsv` (upstream suite sections that only crystalline rejects).

**Decided behavior.** `fill: Option<Paint>`.

Approved on 2026-12-04 (“Erros só do cristalino”): vanilla-parity correction of value casts.


## Shape field and block stroke parity (2026-12-08)

Measurement: at HEAD `4d4a2d50d` (clean tree) the base release binary and the vanilla oracle `lab/typst-original/target/release/typst` (pin in `lab/parity/vanilla.json`) ran every section of visualize/*.typ, layout/container.typ, styling/*.typ, layout/flow/*.typ and layout/table.typ with the shared test preamble. Only `visualize/stroke.typ` `stroke-fields-complex` (`shape does not have field "stroke"`) and `styling/show.typ` `show-selector-where` (`unexpected key "left"`) differed among the sections this package concerns. Base `block.rs:61` held `stroke: Option<Stroke>`; vanilla `layout/container.rs:307` holds `Sides<Option<Option<Stroke>>>`.

What must hold: `BlockElem.stroke` is `Option<Sides<Option<Stroke>>>`; `uniform_stroke` returns the stroke shared by all four sides. This replaces the single-stroke field of the data contract.

Approved on 2026-12-08 (“Sim, continuar”): vanilla-parity correction of shape fields and block strokes without a pipeline phase change.

## Fractional flow spacing parity (2026-12-08)

Measurement: base `01_core/src/entities/elements/block.rs:62-64` held `spacing`/`above`/`below` as `Option<Length>` only; vanilla `lab/typst-original/crates/typst-library/src/layout/container.rs` declares `above`/`below` as `Smart<Spacing>`, and `typst-layout/src/flow/collect.rs:253-258` turns `Spacing::Fr` into `Child::Fr(fr, 2)`. `v(fr)` was represented as a fractional block without its weakness (`stdlib/layout/spacing.rs:100-110` at the base).

What must hold: `FlowFractions { above, below, spacing }` is a `Copy` value with `Default` = no fraction. `above`/`below` hold the effective fractional weight of that side (explicit side first, then `spacing`); the length field of a fractional side holds zero. `spacing` is `Some(weak)` exactly for the block that represents `v(fr)`. `BlockElem` carries it in the crate-visible field `fractions`; observation equality compares it.

Provenance: base commit `e91b0cc2b` (clean tree). Every section of layout/*.typ, layout/flow/*.typ, model/*.typ and visualize/*.typ (and, as a wider control, every other suite file) was compiled with the shared test preamble by the pinned vanilla `lab/typst-original/target/release/typst`, the base release binary and the release binary of the uncommitted working tree of this package (`git diff HEAD --stat`: entities/elements/block.rs, stdlib/layout/block.rs, stdlib/layout/spacing.rs, layout/sequence.rs, layout/sequence/fractional_preflight.rs, eval/observation/elements.rs, content/construction/layout.rs and BlockElem test literals); renders were compared with pdftoppm and word positions with pdftotext.

Approved on 2026-12-08 (“Sim, continuar”): vanilla-parity correction of flow spacing without a pipeline phase change.

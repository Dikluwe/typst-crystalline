# Prompt L0 — `entities/elements/figure_caption` — `FigureCaptionElem`
Hash do Código: cfbb8236

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/caption-projection.toml sha256:b57c37587932a65caedce0b0df5691463ad336b90126a978ea88a7c369432738

**Layer:** L1
**Exclusive consumer:** `01_core/src/entities/elements/figure_caption.rs`

## Evidence and ratified scope

The owner confirmed construction-only scope on 2026-09-21 after L0-only commit
3ac60a578; receipt is in
`lab/history/construction/records/00_nucleo/materialization/typst-passo-1473.md` §8.
Historical upstream 586e1bd43fae6c9a973218163d3165c53ab8d16d,
model/figure.rs:511-591, and the figure_image construction owner establish
the phase boundary: public figure.caption construction, without synthesis
or figure layout in this slice.

## Contract

FigureCaptionElem derives Debug/Clone/PartialEq/Hash and has public
position:Option<CaptionPosition>, separator:Option<Content>, body:Content.
CaptionPosition is closed Top/Bottom; never substitute a broader generic
alignment enum. Casts reject every other string with
`expected `top` or `bottom`, found <valor>` (historical value placeholder).
Position's language default is bottom, settable but without layout effect in
this slice. Separator's language default is Auto by language/region; None
means not explicitly supplied, not a resolved default.

Content::FigureCaption carries Arc. Preserve the documented constructor
Content::figure_caption(body:Content,position:Option<CaptionPosition>,
separator:Option<Content>) and its payload. The historical arrow names
FigureCaptionElem despite the Content constructor naming; that annotation
mismatch is retained as a specification clarification, not a new return type.
plain_text/is_empty delegate to body; content/text maps recurse into body and
Some separator. Equality/hash include all three fields.

## Existing-field reflection: evidence and contract

caption-shape-before.json and caption-after.json in
`lab/results/construction/diagnostics/tekt-v16-figure-casts-2026-10-17`
preserve source/UTC/binaries, validation-result.json HEAD/tree, and pin
9f2b6e8715237cb086899a42873660fe744622e8. Existing projection yielded only
func:figure.caption in CLI, omitting body/getters/fields; json.encode had the
same defect and kind metadata rejected the valid caption function. Upstream
model/figure.rs:510-594 declares Locatable and public position/separator/body
plus synthesized kind/supplement/numbering/counter and internal figure_location.
This correction does not synthesize those additional fields.

Override only existing Element::get_field: body is always known; Some Top/
Bottom yields vertical alignment; Some separator yields original Content;
None stays unknown with no baked default. Content delegates to this owner.
No struct, trait method, constructor, synthesis or phase change.

## Acceptance and excluded work

Preserve local plain_text/is_empty, position/separator traversal, content/text
mapping and equality/hash checks. The reflection correction follows ADR-0127
continuous internal/parity flow: L0 before real getter/metadata/encoder/CLI
RED→GREEN; external corpus keeps body/name expectations. Revalidate all package
gates under 12GiB/no swap/one job; reseal only owners after V15/V26.

Synthesis of kind/supplement/numbering/counter/figure_location, realize() text
combining supplement and Counter::display_at, regional separator defaults,
and upstream's `not known at this point` for unsynthesized fields remain out
of scope. Here absent synthesized data is an absent field, an intentional
mechanical difference. Reopening requires its own measurement/ADR-0127 gate.
FG1/SY1 remain incomplete per the package's follow-ups.md. No pending API is
authorized by field reflection.

## Historical record

`lab/history/prompt-consolidation-2026-10-18/records/00_nucleo/prompts/core/entities/elements/figure_caption.md` preserves the original chronology and evidence.

## Figure, counter and introspection parity (2026-12-07)

Measurement and the full section list are recorded in `00_nucleo/prompts/core/compiler/eval/rules/apply.md` (same section). Vanilla gives a Figure's caption the synthesized fields `kind`, `supplement`, `numbering` and `counter` (`lab/typst-original/crates/typst-library/src/model/figure.rs:410–418`, fields `:584–597`); a caption show rule reads them (`model/figure.typ` `figure-and-caption-show`). At base the carrier had no place for them (`01_core/src/entities/elements/figure_caption.rs:35–42`).

What must hold: `FigureCaptionElem` gains `synthesized: Option<Arc<CaptionSynthesis>>`; `CaptionSynthesis` holds the Figure's resolved `figure_kind` and the Values of `kind`, `supplement`, `numbering` and `counter`. Only a Figure's prepared fields set it (`realize/figure.rs`, `synthesized_fields`); the constructor and `Content::figure_caption` leave it `None`, so a directly constructed caption still publishes only position, separator and body, and the carrier never infers defaults (claims `known-fields-order` and `no-standalone-synthesis` of the caption-projection nucleus hold: the data are the Figure's, projected after the known fields). `get_field` returns the stored synthesized values; maps and equality carry them unchanged. The separator default and `figure_location` stay unsynthesized. This replaces the contract sentence “Equality/hash include all three fields.” (now all four fields) and narrows “Synthesis of kind/supplement/numbering/counter/figure_location ... remain out of scope.” to `figure_location`, the separator default and the `realize()` text. RED-first test: `synthesized_caption_exposes_figure_fields`.

Provenance: base commit `c68510984` (clean tree), release product binary SHA-256 `a64b315aed05de23a6cd7cace4eac80b66822103df4c69849fb222efb5595c74`; after: uncommitted working tree of this package (files listed by `git diff HEAD --stat`), release binary built from this sealed tree (its SHA-256 is recorded in the package report); pinned vanilla `a6dcd82927b2a44bb089bc9151e29566e84e7d5a`, SHA-256 `e36333ee02be2066646ad632996d92468af9a60b834c6e518ce00ccf3221bb3b`. Every section of `lab/typst-original/tests/suite/**/*.typ` ran with the standard preamble from a scratch directory under `lab/typst-original/tests`, removed afterwards.

Approved on 2026-12-07 (“Sim, continuar”): vanilla-parity correction of figure fields, counters and introspection without a further pipeline phase change.

# Prompt L0 — `entities/elements/outline` — `OutlineElem`
Hash do Código: 09e10c96

**Layer:** L1
**Exclusive consumer:** `01_core/src/entities/elements/outline.rs`
**Architecture:** ADR-0105 model D; user element, outside DEBT-58.

## Contract

Content::Outline holds Arc<OutlineElem>. OutlineTarget derives Debug/Clone/
Copy/PartialEq/Eq/Hash/Default, with default Headings plus Figures and Tables.
Targets select heading TOC, Introspector::figures_for_lof and tables_for_lot.
OutlineIndent derives Debug/Clone/PartialEq/Hash with Auto,Bool(bool),
Length(Length),Function(Func). Historical upstream 0.14.2 accepted length/
function/auto; Bool preserves crystalline compatibility. Auto/Bool(true)
activate heading indentation, Bool(false) disables it. Length/Function are
accepted/stored; specific rendering remains a separately scoped ADR-0054 debt.

OutlineElem derives Debug/Clone/PartialEq/Hash, not Eq (Content lacks Eq),
and has public title:Option<Content>, depth:usize, indent:OutlineIndent,
target:OutlineTarget, plus the private presence state specified below.
Depth/indent apply to headings. Custom title is preserved; omitted title uses
target defaults. The original literals "Índice", "List of Figures", "List of
Tables" and later localized-default evidence are historical product behavior,
not permission to force a new language or erase localization.

Content::outline() uses outline_with(None,3,Auto) with Headings;
outline_with(title,depth,indent) preserves those inputs. lof(title)/lot(title)
use Figures/Tables, depth 1 and Bool(false). with_target(title,depth,indent,target)
returns exactly those four fields. The 2026-08-13 source check at outline.rs:87-94
corrected an invalid two-argument example/raw bool: preserve the four-argument
signature and typed OutlineIndent.

plain_text is empty; is_empty defaults false. Both maps recurse into title
and preserve depth/indent/target. get_field defaults None; element_kind is
Outline, to_payload Outline. Keep locatable/queryable payload-based consumers.
Equality/hash compare all public fields and private presence state.

## Explicit title: evidence and ratification

At baseline fe3209458, omitted title and title:none collapsed into Option and
both generated Contents; measured upstream omission localizes the default,
explicit none suppresses title. Human approval on 2026-09-15 authorizes private
supplied-title state without a new Typst-reflectable field. Omitted resolves
default, explicit none has no title, supplied Content survives. Clone/hash/
equality/map_content retain presence; internal constructors explicitly choose
one of three forms. This approval supersedes the archived PROPOSED heading.

## Explicit indent: evidence and contract

Baseline2ff1a23d4 could not distinguish default auto from explicit indent:auto,
needed to apply a set rule only to omission. Preserve private supplied-indent
state without changing existing public signature or adding a Typst field.
Clone/hash/equality/both maps and causal realization identity preserve it.
An internal operation may replace omitted indent with inherited style and
mark it resolved; explicit values, including auto, are never overwritten.
Acceptance must preserve these presence distinctions, defaults, locatability
and recursive title transformations.

## Historical record

The original specification and its construction chronology are preserved in
`lab/history/prompt-consolidation-2026-10-18/records/00_nucleo/prompts/core/entities/elements/outline.md`. Historical observations are not a new parity certification.

## Layout family package

`given` records title and depth presence; `with_declarations` applies declared ones the call left out.

Approved on 2026-11-26 (“Aprovo A–E”): `00_nucleo/diagnostics/layout-package-2026-11-26.pt-BR.md`.

## Image figure target (2026-12-12)

Measurement (HEAD `e330e9760770554aa7959ac10ee82b26eafb4a02`, clean tree, debug binary SHA-256 `a257bc3ab2ac4e396ba8ae759a8c551b1b2f346f4bf04ce90ef6cc35f0db5dee`; pinned vanilla `a6dcd82927b2a44bb089bc9151e29566e84e7d5a`, SHA-256 `e36333ee02be2066646ad632996d92468af9a60b834c6e518ce00ccf3221bb3b`; cases and output in `lab/results/construction/diagnostics/figure-outline-parity-2026-12-12/`, 2026-12-12T20:59Z): `outline(target: figure.where(kind: image))` listed table and text figures too (vanilla lists only image figures).

What must hold: `OutlineTarget` gains `Images`, the figures of kind `image`; `Figures` stays every figure kind and `Tables` the figures of kind `table`.

Approved on 2026-12-12 (“Approve phase change”): figure outlines move from layout to the post-introspection eval realization (ADR-0127 pipeline phase change), as a vanilla-parity correction.

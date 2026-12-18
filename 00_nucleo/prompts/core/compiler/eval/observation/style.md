# L0 — compiler/eval/observation/style
Hash do Código: 2ea307b8

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/eval/observation-relation.toml sha256:6f6d86b0ee72d314a84d86b12f9524b2959e075b29f99fcf6d2de9f30a4b338a
- 00_nucleo/prompts/_nuclei/set/declared-properties.toml sha256:f6c29c882bcf71b8a9c01b5821c5de90850ae02f92c81cc18162cdfd6299a5db

**Layer:** L1
**Exclusive consumer:** `01_core/src/compiler/eval/observation/style.rs`
**Governance:** ADR-0107, ADR-0129, ADR-0130.

## Source evidence

The current exclusive consumer defines the following owned boundaries:

- `01_core/src/compiler/eval/observation/style.rs:11` — `impl ObservationEq for crate::entities::style_chain::StyleDelta {`.
- `01_core/src/compiler/eval/observation/style.rs:62` — `impl ObservationEq for crate::entities::font_list::FontFamily {`.
- `01_core/src/compiler/eval/observation/style.rs:81` — `impl ObservationEq for crate::entities::font_list::FontNamePattern {`.
- `01_core/src/compiler/eval/observation/style.rs:99` — `impl ObservationEq for crate::entities::font_list::Covers {`.

## Contract

Own observation of styles, font lists/names, language, direction and associated
typographic carriers. Preserve order, presence, explicit values and deltas.
Do not resolve the cascade, font fallback or rendering. Do not invent derived
fields outside causal carriers. Equal styles are Same; a covered causal
difference is Different; opaque unproven state must not become Same.

## Acceptance

Verify the owned behavior through local tests and its existing integrations.
Preserve public paths and observable results. Ownership, nucleus integrity and
lineage checks must remain valid; no unrelated consumer is authorized by this prompt.

## Captured raw style-chain observation

Measured 2026-10-19: StyleChain's private StyleNode stores delta plus parent
(entities/style_chain.rs:275), and this owner already compares all StyleDelta
fields at style.rs:11. RED8's actual own-hidden Figure query exposes recipes
whose captured styles require a storage proof; resolving them with collapse
would discard shadowed causal values and violate the observation nucleus.

Compare StyleChain through its crate-private borrowed raw_deltas traversal.
Preserve exact head-to-parent node order, length, empty-node presence, and every
StyleDelta causal slot through the existing full observer. Never collapse,
resolve inheritance, skip shadowed values, or accept shared Arc identity as
proof of an opaque slot. Fully comparable equal chains are Same, a proven
node/value/order/presence difference is Different, and otherwise opaque data
remains Unproven. Test independent equal chains, reversed nodes, empty nodes,
changed shadowed values, and a shared opaque dynamic value hidden by an inner
custom declaration. No change to global Func observation or query contracts.

## Get rules package

The `declared` channel of a delta records set-rule arguments for get rules only and is not observed; the effect of a set rule is observed through the other channels.

Approved on 2026-12-01 (“Aprovo A–D”): `00_nucleo/diagnostics/get-rules-package-2026-12-01.pt-BR.md`.

## Highlight runs and strokes (2026-12-17)

**What must hold.** The observation relation of two deltas also compares `highlight_stroke`. Transport for the highlight package; behaviour and measurement in `00_nucleo/prompts/core/compiler/layout/line_commit.md` and `00_nucleo/prompts/core/compiler/stdlib/text/deco.md` (sections “Highlight runs and strokes”, 2026-12-17).

Provenance: base commit `0079234a99` (clean tree), crystalline release product binary SHA-256 `20c00c6d8d36b32d91d06bc8afc074bf8459fc8d46c70760fc8b0167059a2adf` (same product code as the base) and the pinned vanilla `lab/typst-original/target/release/typst`, rendered on 2026-12-17 at 22:45 (UTC−3); upstream section `text/deco.typ:highlight-stroke`.

Approved on 2026-12-17 (“Sim, tekt-error”, “Sim, highlight”): vanilla-parity correction of highlight geometry, of highlight strokes and of the default highlight fill, without a pipeline phase change; reviewed and approved by the user on 2026-12-18 (“Sim, aprovo”).

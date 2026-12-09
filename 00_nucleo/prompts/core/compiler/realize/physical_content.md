# L0 — compiler/realize/physical_content
Hash do Código: 88db781d

**Layer:** L1
**Exclusive consumer:** `01_core/src/compiler/realize/physical_content.rs`
**Governance:** ADR-0107, ADR-0109, ADR-0127, ADR-0129, ADR-0132.

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/content/symbol-identity.toml sha256:5060f0989415e92d54eab2a82afd84ba11472aef635d15830f9fb6ee3469aea9
- 00_nucleo/prompts/_nuclei/layout/physical-number-outline-eligibility.toml sha256:ab006ebec30a3716a79ce2f93bc1716f7ed6f09a49ed370450865897e613de56

## Purpose

Pure content-tree predicates for the physical running-content candidate. The L3
context session and its `page_running` child
(`00_nucleo/prompts/infra/pipeline/context_stabilization.md`,
`00_nucleo/prompts/infra/pipeline/context_stabilization/page_running.md`) decide
with them whether to select the physical channel and whether a retained binding
capture is unchanged. No World, evaluation, layout, closure execution or I/O.

## Public functions

- `pub fn same_running_capture(left: &Content, right: &Content) -> bool` — true
  only when both are the same carrier variant (`Source`, `ShowRecipe`, `Realized`,
  `Located`, `Styled` or `Sequence`) sharing the same `Arc`. Every other variant is
  false. Only the exact immutable outer capture proves unchanged execution inputs;
  producer-object continuity separately permits allocation-frame retention, not
  binding reuse. Never replace this nominal `Arc` proof with payload, Func, style
  or Content equality.
- `pub fn has_reached_physical_content(content: &Content) -> bool` — whether a
  reached static visual member is physical content: a `Repeat`, a heading
  `Outline` (`OutlineTarget::Headings`), or a `SetPage`/`PageRun` whose numbering
  is `Some(Some(Numbering::Pattern(_)))`.
- `pub fn has_potential(content: &Content) -> bool` — whether the tree can select
  the physical channel: any `SetPage` or `PageRun` (also below `Located`) with a
  content header or footer or a present background or foreground, or
  `has_reached_physical_content`.

## Reached-member invariants

- Inspect reached visual members only, through the public Content surface:
  `Source`, `ShowRecipe` and `Located` delegate their body; `Realized` its visual,
  never its original; `PageRun` its ordinary body plus its own numbering
  declaration; `SetPage` only its numbering, never its operational templates.
- Resolved Table cells, else `items`, else raw children, header and footer, then
  caption; TableCell resolved visual, else standalone visual, else body. Outline
  inspects its title and realized body; OutlineEntry its element, fill and prefix.
- Opaque functions and dynamic leaves are not executed or inspected
  (`Numbering::Func` is not eligibility). Dormant templates stay dormant.
- `Content::map_content_pre` and the core static visitor are not used; the
  traversal is a closed nominal match with no `_ =>` arm (V16).

## Tests

`tests`: a heading Outline, a `SetPage` with pattern numbering and a `PageRun` with
pattern numbering have potential; a `Realized` whose original is the Outline, a
figure Outline, cleared numbering, function numbering and `Empty` do not, and no
opaque function runs.

## Retained evidence

- Readiness physical eligibility: `readiness-fixes-2026-10-28/` receipts and the
  human approval `physical-number-outline-approval.json` (review SHA-256
  `9d52d041904a94221cae76e4d9d394afd3a758be31e0e4b8845c6839a0dcdc87`).
- Repeat eligibility: `lab/results/nested-fractions-repeat-2026-10-21/phase-approval.json`.
- Binding authority: `lab/results/set-page-deferred-corrections-2026-10-21/red-2/tests.log`.

## L3 package B (2026-12-04)

Moved from `03_infra/src/pipeline/context_stabilization/page_running.rs` at
`43856f275`: `same_running_capture` (`page_running.rs:177`),
`has_reached_physical_content` (`page_running.rs:342`) and `has_potential`
(`page_running.rs:672`), without logic changes. Test moved:
`readiness_physical_eligibility_is_reached_nominal_content` from
`03_infra/src/pipeline/context_stabilization.rs:4161`. The reached-member rules
above were moved from
`00_nucleo/prompts/infra/pipeline/context_stabilization/page_running.md`
(§Approved Repeat eligibility without running marginals, the classifier part of
§Approved readiness physical eligibility, and the `same_running_capture` clause of
§Immutable binding authority across partial physical discovery).

Approved on 2026-12-04 (“Sim, confirmo”): L3 package B, moving content-tree interpretation to L1 owners.

## Spacing, smallcaps and bibliography parity (2026-12-08)

This owner only follows the new `all: Option<bool>` field of `Content::SmallCaps`: read-only matches bind the body and ignore the field; any reconstruction keeps the same `all`.

Approved on 2026-12-08 (“Sim, continuar”): vanilla-parity correction without a pipeline phase change.

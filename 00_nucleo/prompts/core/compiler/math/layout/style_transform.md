# L0 — compiler/math/layout/style_transform
Hash do Código: 2d9d4d2e


Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/content/source-origin.toml sha256:059eb35863a413593c98fb7195a521e3d019dadf461433e9c42422218be89065
- 00_nucleo/prompts/_nuclei/content/symbol-identity.toml sha256:5060f0989415e92d54eab2a82afd84ba11472aef635d15830f9fb6ee3469aea9


## Ownership and evidence

Layer L1. Exclusive productive consumer: `01_core/src/compiler/math/layout/style_transform.rs`. The original logic was in `01_core/src/compiler/math/layout/mod.rs:2263-2732` at HEAD `4e2a321ce`, clean tree, 2026-09-30 23:49:20 UTC. This is internal extraction; inspection is neither new parity evidence nor a performance measurement.

## Contract

Own recursive application of default mathematical italics and explicit glyph styles. Preserve MathStyled axis precedence, size wrappers, attachment slot presence, content morphology and immutable input. This unit performs no geometric layout or callback execution. Preserve public contracts, pipeline phase, defaults, compatibility, static dispatch and L1 purity.

## Acceptance

L1 tests, `cargo build` and `crystalline-lint .` must pass. Do not infer performance gains.


## Ratified transparent source transformation

Prior evidence:
`lab/results/construction/diagnostics/table-origens-d08b3c2-2026-10-07/baseline.json.gz`,
with HEAD/working tree/UTC/sources/argv/binaries at historical pin
`9f2b6e8715237cb086899a42873660fe744622e8`. Existing ShowRecipe/Located/Realized
branches have the corresponding transparent operation; Source must not leak as
an observable element. Human approval `confirmo`, 2026-10-07, is preserved in the
final `lab/history/construction/records/00_nucleo/materialization/table-origens-d08b3c2-2026-10-07.md`;
the nested contract.md is the pre-approval candidate.

workspace-eighth/p966 demonstrates raw phi/psi under Source. Default/explicit
mathematical glyph transformation traverses Source.body while preserving origin,
axes/sizes/slots and MathStyled precedence. Do not flatten containers to text or
change phase/layout. Preserve exclusive ownership/static dispatch; no I/O,
new signature/trait/flag or eval↔layout phase change. C2/C/macro tests/collections,
builds and lineage remain required before certification.

## Approved batch E integration

Measurement: pre-E inputs and bilateral reflection in
`lab/results/symbol-identity-2026-10-23/{baseline.json,before/receipt.json,additional/receipt.json}`.
The owner approved the native Symbol declaration on 2026-10-23.
Preserve native Symbol through default and explicit math glyph mapping, retaining all characters; share existing glyph-style algorithms and avoid changing math geometry.
Preserve the existing unit responsibility and all other variants/effects; no public contract beyond the approved Content addition or phase move.

Measured selected-string-class/receipt.json shows native Symbol multi-character arrow and sum remain upright locally but math-italic per scalar upstream. Apply default and explicit glyph styling per scalar of a Symbol string (including preservation of variation selectors) without changing the native variant or legacy MathIdent/MathText behavior. No symbol-name lookup is authorized by a selected text string.


## Class carrier glyph transformation

### Measurement before decision

lab/results/construction/diagnostics/readiness-fixes-2026-10-28/math-class-style-before/receipt.json binds twelve
source cases to immutable binaries/current oracle/UTC/HEAD/diffstat/archive;
math-class-findings-before-decision.json verifies this consumer unchanged from
that build through physical15. Class math body x remains roman locally while
native emits mathematical italic; outer bold is lost while inner bold works.
Nested class repeats the loss. Literal string x correctly remains roman and
upright controls pass. Existing bold-string also differs without class and
remains an independent negative. style_transform.rs:35 and the explicit helper
fall through on MathClassOverride; native math/mod.rs:227 declares a spacing
class override with an otherwise normally styled body. This is semantic glyph
style and carrier preservation, not a Rust structural-equality requirement.

### Exclusive correction and acceptance

Both existing glyph transformation helpers recurse into MathClassOverride.body
and rebuild with the same class via the existing constructor. Preserve Source
origins, nested class values, MathStyled inner-axis precedence, sizes/cramped/
attachment bits and literal Text behavior. Neither class identity nor an outer
spacing override disables mathematical glyph style. Default must leave quoted
Text unchanged; explicit bold/upright of Symbol follows the same existing
mapping as an unwrapped Symbol. Do not fix quoted-bold by coercing Text to math.
Require RED for default/outer bold/nested class plus literal/upright/inner-style
controls; bilateral source/render checks must retain unrelated bold-string
negatives. No geometry/callback/public/default/phase change is authorized.
Continuous ADR-0127: L0 first, RED→GREEN, seals and full existing validation.

## Realized show-rule output takes the math defaults (2026-12-22)

Under `00_nucleo/prompts/core/compiler/math/layout/mod.md` (“Set and show text styles over math (2026-12-22)”) realized show-rule output in math is laid out from its visual content. `apply_math_default` descends into that visual content, keeping the original, so the letters a show rule produces in math take the default math style as in vanilla, where show-rule output in math is realized as math (`lab/typst-original/crates/typst-realize/src/lib.rs:302-311`).

Approved on 2026-12-22 (“p f g”): vanilla-parity correction of set and show text styles over math, without a pipeline phase change; reviewed and approved by the user on 2026-12-22 (“Sim, aprovo”).

## Leaves are styled through codex selection (2026-12-23)

Measurement, source and classification: see “Styled characters come from codex (2026-12-23)” in `00_nucleo/prompts/core/entities/math_style.md`, measured on base `3359046e0ab29f5aed7f167cc81de4c4791bb5ae`.

What must hold: `apply_math_default` and `apply_math_style` style symbol leaves character by character with `styled_chars`, passing an omitted italic on to it. An identifier or text leaf of one character follows the same rule; a longer one is never italic by itself. The default no longer depends on a predicate of italic letters, so every character with a default form takes it, including Hebrew letters.

Approved on 2026-12-23 (“Sim, pacote das letras”): vanilla-parity correction of math character styling, without a pipeline phase change; reviewed and approved by the user on 2026-12-23 (“Sim, aprovo”), including the three `codex` names in the L1 allow-list.

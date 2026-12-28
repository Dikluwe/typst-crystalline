# L0 — compiler/math/layout/external_bridge
Hash do Código: 8e9891f4

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/layout/physical-page-occurrences.toml sha256:b33f2e3c6238da01aa48783aecee6a8b6153b4f36ddcdc23edfe78434bae5b42
- 00_nucleo/prompts/_nuclei/paragraph-bidi-origin.toml sha256:a4a76bdb3fa5069232468af724106217bcd1dc85231c9d2cf54b4da69e241425
- 00_nucleo/prompts/_nuclei/text-gradient-paint.toml sha256:fa3c28e2415136777f2f215bb4e3e2cf8501a15ecb41b063d5368e232e7ccd4d

## Ownership and evidence

Layer L1. Exclusive productive consumer: `01_core/src/compiler/math/layout/external_bridge.rs`. The original behavior was in `01_core/src/compiler/math/layout/mod.rs:1325-1580` at HEAD `6fc546566`, clean tree, 2026-10-01 01:04:22 UTC. This is internal extraction, not a new parity or performance measurement.

## Contract

Lay out external content inside math and recursively traverse vertical ink. Preserve injected metrics, local style chain, baseline anchor, flattened top-level items, textual fallback for an empty frame and Group/Link traversal. Preserve the public contract, pipeline phase, defaults, compatibility and L1 purity.

## Acceptance

The L1 suite, `cargo build` and `crystalline-lint .` must pass. Do not infer performance gains.

## Ratified bidi carrier adaptation

Before decision, `lab/results/construction/diagnostics/bidi-contexto-2026-10-05/inventory.json`
identifies this unit's references and exclusive owners. Manifest 1ae7513e's
contract was confirmed. Adapt uncertified constructors with None and read patterns
with `..`, preserving existing language observables. Transformations follow the
pinned origin nucleus without expanding phase/API.

## Ratified complete text size

### Evidence before decision

`lab/results/construction/diagnostics/text-argumentos-2026-10-17/before.json.gz`,
before-measurement.json.gz, morph-before-measurement.json.gz and audit.json
preserve HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, uncommitted working tree,
UTC, status/diffstat, sources/L0/binaries/argv and historical pin
`9f2b6e8715237cb086899a42873660fe744622e8`. named-em measures A at 0pt versus
24pt; affine 3pt versus 27pt; nested over 18pt measures 0pt versus 36pt. All six
Size/Color/body permutations are accepted by the pin and rejected by Tekt.
Positional set 18pt is ignored (12 versus 18pt). Pinned text/mod.rs:290,303,
924–930,1136–1142 and args.rs:178–247 establish typed search, named preference,
remaining body and composition. style_chain.rs:513–517 and constructor.rs:123
discard em; collapse at style_chain.rs:394–395,419–422 uses top-wins where size
needs a fold. Size/scope is observable language; Rust representation is an
internal choice. Infer no historical intent. Restoration, Raw, heading, math,
capture/show, duplicates/spans, zero/negative or metric failures can refute it.
The equality probe refuted comparing declared values: the pin returns true for
text(size:2em)[A] == text(size:24pt)[A]. Pinned StyledElem::eq at
content/mod.rs:779–782 compares child. That equality defect requires independent
correction; a complete size type does not close that axis.

### Ratification and limits

The human approved the complete-size package and its two public contracts in
manifest `771f5fd3d36545eb4b4fb7f0c0f2c91061470d1f010fc9a887b001a636d8feba`.
Require implementation and S1–S16 tests under 12 GiB/zero swap; no release/merge/
push. Reseal only after implementation and a valid graph. RG1 remains independent.

### Exclusive bridge responsibility

The bridge adapter supplies Style::Size with absolute Length converted from
resolved Pt. Preserve origin, box, glyphs and effective external-bridge size.


## Planned direct Equation source bridge

### Measurement before correction

`lab/results/set-page-header-implementation-2026-10-21/route-probes11/receipt.json`
records the source-bound diagnostic11 product and the pinned vanilla
`bd5ebec285505889e8ff1d4f68804ab147a699f3`. Actual public syntax
`math.equation(metadata("equation-child"))` and
`math.equation(figure([EQUATION CHILD], caption: none))` both succeed in the
oracle and fail source-plan verification in the product. Ordinary `$a + b$`
succeeds with equal typed observations in both. Exact before source/L0 bytes,
hashes, UTC and working-tree provenance are archived in
`agents/layout/equation-bridge-before.json.gz` under that implementation root.

The source plan already declares EquationBody and recursively plans the direct
body according to the existing semantic partition. The equation painter calls
MathLayouter without that cursor; its external bridge creates an isolated
unplanned Layouter. Therefore required direct-body facts cannot be admitted by
actual painting. This is a missing internal handoff within the human-approved
physical-page phase, not authorization to open terminal MathSequence subtrees.

### Exclusive correction

Factor the existing typed TextStyle projection and external-frame composition.
The planned path consumes the frame painted once by the parent Layouter using its
actual resources and transaction; it never creates a second temporary painter.
The existing unplanned temporary-painter path remains unchanged. Retain real
FrameItems for final position projection, but exclude authenticated private
position markers from the planned frame's ink/width/empty-paint calculations.
A marker-only zero-paint action retains zero extent and all markers; markers are
not visible shapes. Preserve existing plain-text fallback and baseline/axis
anchoring. This does not authorize new math descendant coverage or public APIs.

## Ratified A/B direction defaults — 2026-11-01

### Measurement and approval before code

Source anchors and runtime counterexamples are preserved in
`lab/results/construction/diagnostics/issue-8990-residuals-2026-10-31/`
before receipts, pinned-documentation.json and gate-default-direction-proposal.md.
Current source/owner bytes, exact concurrent diffstat and UTC are fixed in
`lab/results/construction/diagnostics/issue-8990-ab-2026-11-01/before-state.json`.
The same causal paths still read only explicit text.dir or discard Auto; the
operator delegate does not establish a local mathematical base. Those are
language defaults/semantic bidi inputs; font IDs/IR/byte equality are mechanics.
The human explicitly approved A and B on 2026-11-01, preserved in approval.json,
for proposal SHA-256 a2a9737c7960cb400b2899ac60c3b02e04f0823f6a9cc388ceee385663f214ca.
ADR-0127 default gate is satisfied for this bounded package only.

### Exclusive responsibility

Transport an already-resolved horizontal TextStyle.dir into the existing reconstructed Styles as canonical text.dir, when present. Absence stays absent. Existing inner Styled direction/Auto must override that outer bridge style. Preserve all other properties, glyph provenance, baseline/width, callbacks and original content; no synthetic default is introduced by this bridge.

### Acceptance and limits

Require tests first and functional RED before implementation, then GREEN;
measure he/ar/en/absent language, explicit LTR/RTL, Auto reset, inherited
language and scope restoration, geometry/paint and existing RTL #8990 controls.
Keep the six prior physical RTL-Hebrew punctuation negatives separate; this
package does not ratify a new fallback-font policy or general RTL mathematics.
Revalidate core/math/shaper tests, RAM-only build, lint and paired lineage,
with exact source/UTC/diffstat provenance and restricted resealing after a
valid V15/V26 graph. Preserve all concurrent changes and every other owner
responsibility; no commit/push, new public API, Nucleus or phase is authorized.

## Approved text gradient package

On 2026-11-24 the owner approved (“Aprovo o pacote”) the scope in
`00_nucleo/diagnostics/text-gradient-fill-package-2026-11-24.pt-BR.md`, including
the measured RED cases and the limits. External styles preserve the text Paint.
Apply the pinned text-gradient-paint nucleus. Verify a gradient case that asserts
paint, a solid control and the absence of tiling on this route.

## Locatable elements parity (2026-12-04)

See the measurement and evidence in
`00_nucleo/prompts/core/compiler/introspect/locatable.md` (same section).

Evidence: `layout_external` lays embedded content out in a temporary
Layouter; with Raw locatable its position marker reached the equation
frame and indexed a capture of the document Layouter, moving another
element's position (`= A $ x #raw("r") y $ ... #emph[e]` on page 2 reported
page 1).

Decided behavior: the items of the temporary Layouter enter the equation
without position markers (`geometry_items`), as the planned path already
measures them.

Approved on 2026-12-04 (“Sim, corrija”): vanilla-parity correction of locatable elements.

## Sizer and region of external images (2026-12-25)

**Measurement.** Measured 2026-12-25 on `2bbd19651b` (clean tree) against the
pinned vanilla (`e36333ee02be2066…`), on a 160pt page with 10pt text. The isolated layout of external
content has no image sizer and no width, so an image has no size, and a large
one would not be fitted to the region.

**Classification.** Language: what the document shows (ADR-0107). Parity
correction, continuous flow (ADR-0127).

**What must hold.** The isolated layout uses the sizer of the formula. When the
external content is one image, also when located, its width is the region's;
other content stays unbounded.

Prepared on 2026-12-25; reviewed and approved by the user on 2026-12-25 (“Sim, aprovo”).

## Extents of decorated text (2026-12-25)

**What must hold.** The lines and shapes of a text decoration are painted with
the external content but do not count in its ascent, descent or width, as in
vanilla, where a decoration does not change the frame of the text. Measurement,
source and classification: see “Decorated markup text in a formula
(2026-12-25)” in `00_nucleo/prompts/core/compiler/math/layout/mod.md`.

Prepared on 2026-12-25; reviewed and approved by the user on 2026-12-25 (“Sim, aprovo”).

## Lost formula content (2026-12-28)
Measured at `94aa75b165` (clean export) against the pinned vanilla; probes in
`recuperacao-2026-12-27/levantamento-math`. Internal parity correction under
ADR-0127 continuous flow.
`#[@h]`, `#ref(<h>)` and figure captions inside a formula were lost or printed
raw because the temporary Layouter received an empty introspector. It now
receives the document introspector carried by `MathLayouter`; without one it
keeps the empty introspector. Position markers stay filtered and the temporary
Layouter still publishes nothing to the document. Footnotes inside a formula are
not covered by this package.
A figure inside a formula centered itself in an infinite width and wrote `inf`
into the PDF, which dropped the rest of the page. Like an image, a figure (also
realized or located) receives the region width.
The figure then centers itself in that width, so its items are moved back to the
start of the box: inside a formula it occupies only its own width.

# L0 — compiler/math/layout/sequence_composition
Hash do Código: f50dcb44


Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/content/source-origin.toml sha256:059eb35863a413593c98fb7195a521e3d019dadf461433e9c42422218be89065
- 00_nucleo/prompts/_nuclei/content/symbol-identity.toml sha256:5060f0989415e92d54eab2a82afd84ba11472aef635d15830f9fb6ee3469aea9


## Ownership and evidence

Layer L1. Exclusive productive consumer: `01_core/src/compiler/math/layout/sequence_composition.rs`. The original behavior was in `01_core/src/compiler/math/layout/mod.rs:1729-1832,1834-1906` at HEAD `6fc546566`, clean tree, 2026-10-01 01:04:22 UTC. This is internal extraction, not a new parity or performance measurement.

## Contract

Prepare linear math sequences, resolve weak spaces/class gaps and concatenate MathBox horizontally. Preserve grid-branch selection, child order, baseline-relative item translation and text adjustment. Preserve the public contract, pipeline phase, defaults, compatibility and L1 purity.

## Acceptance

The L1 suite, `cargo build` and `crystalline-lint .` must pass. Do not infer performance gains.


## Nominal source-transparent sequence projection

### Evidence before decision

HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, uncommitted working tree;
`lab/results/construction/diagnostics/tekt-v16-math-layout-2026-10-17/before.json.gz`
retains UTC, sources/L0/hashes/configuration, status and exact git diff HEAD --stat;
initial-ten-owners.json.gz preserves the first snapshot. contexts.json,
all-contexts.json and wildcard-inventory.json retain AST/spans from the pinned
CI parser. The previous suite passed on the same input code, reconfirmed by hash.

source-probe-before.json measures inline limits at width 7.2pt versus 12.912pt
with Source. source-family-before.json preserves the first 12 pairs (11
differences). source-family-supplement.json and analysis preserve 23 attributable
pairs (19 differences, 4 equal controls): limits, kerns, Op.text, accents/dotless,
supports, matrix alignment, spacing, sequences, stretch and class.
source-lines-before.json measures the same equation at two lines versus one and
last baseline 16.2 versus 0 under Source despite equal extents. Geometry,
extractable identity and equation metadata are observables; bytes/pointers/Rust
equality are not. The content-source-origin nucleus already requires transparency;
inspection finds helpers classifying wrappers instead of their bodies. Infer no
historical intent or global parity. The supplemental analyzer's 24-versus-23
count error was corrected from valid original stdout without rerunning or
counting the analyzer error as functional RED.

### Exclusive prescription

Normalize Source in existing reads of AlignPoint/Linebreak, weak space, next
material sibling and punctuation MathText. Reapply proven origin in the derived
punctuation view through the existing helper. The spacing view also recognizes
Source(Text) and carries its origin when producing transient MathText. Do not
modify author nodes, remove explicit spaces or use extractable text as geometry.
Preserve terminal whitespace without following material versus weak spaces
between material.

Replace only the selected fallback with the current nominal complement of
unconditional arms, preserving bodies/guards/order. Guarded variants remain in
the complement when the guard fails. The attach owner's Option projection is
the sole structural exception: None returns through ?, Some enters a nominal
normalized-Content match without a deep pattern; that remains its own boundary.

L27: sequence_composition.rs:57, layout_sequence, Content. Exclude only Empty;
HSpace is guarded and remains in the complement when its condition fails.
Retain the previous body for variants outside the sought property and broaden
classification only by the specified Source transparency.

### Acceptance and limits

L0 before code. This ADR-0127 internal parity correction adds no public field/
signature/trait, dependency, product flag/default, compatibility break or phase.
V19 groups share their previous body with per-case justification; notes remain
visible and do not prove execution coverage per alternative. No allow/expect,
threshold increase, @ capture or hidden match in if-let/matches!. Only named
transparency/shallow restructuring changes functional code; do not change
formulas/constants or relax expectations. Require functional Source RED and
structural warning/probe RED before repair; afterwards regression GREEN, zero
emitted-site V16 and future sentinel review of all 36 sites (including new
Content-under-Option projection) using copied Content/Value/MathStyleKind/FrameItem
in a disposable real workspace compiling cfg(test). Current scrutinees/functions/
composition change only as specified; revalidate AST/replay, signatures and other
owners.

Gates: full workspace suite, build, fmt, workspace/all-targets Clippy -D warnings
-D unfulfilled_lint_expectations, Rustdoc -D warnings with four indexes,
strict/reverse V1/V5/V15/V26, full differential SARIF and diff-check. Expected V16
170→152; new V19 only from prescribed groups/new observer; no V20 growth.
Other violations remain pending. Freeze sources during gates; MemoryMax 12 GiB,
zero swap, one Cargo job, heavy commands sequentially. No commit/push/release or
CI pin change. Lint closure does not prove RAM gain, AI-reading benefit or
complete parity.

## Approved batch E integration

Measurement: pre-E inputs and bilateral reflection in
`lab/results/symbol-identity-2026-10-23/{baseline.json,before/receipt.json,additional/receipt.json}`.
The owner approved the native Symbol declaration on 2026-10-23.
Apply the pinned Symbol claims in this consumer’s existing exhaustive projections and match arms.
Preserve the existing unit responsibility and all other variants/effects; no public contract beyond the approved Content addition or phase move.

## R3 native Symbol grapheme composition

Evidence precedes this decision in `00_nucleo/prompts/core/compiler/math/layout/mod.md` and `lab/results/math-geometry-r3-2026-10-23/before/receipt.json`; actual RED in `red-tests/receipt.json` proves omitted independent advances and unsplit payload. Pinned `math/ir/resolve.rs:326–358` creates one glyph per grapheme. Compose the native Symbol's transient glyph nodes through existing sequence spacing and hconcat; keep selectors/combining marks attached with Unicode grapheme segmentation, preserve the authored public Symbol, and measure each cluster once. The owning dispatch/flatten projection delegates here, retaining source spans and neighboring boundary classes. No entity/public API, phase, callback or exporter change. Existing MathIdent/Text lexical runs remain unchanged. RED→GREEN and complete PDF/SVG comparisons at 0.001 pt are required under continuous ADR-0127.


## Issue 8973 — measured lr sizing and linebreak correction (2026-10-31)

### Measurement before decision

`lab/results/construction/diagnostics/issue-8973-2026-10-31/before-state.json`,
before-sources.json, before/receipt.json and before-relative/receipt.json
bind dirty HEAD, exact diffstat, UTC, sources and freshly built product bytes.
The oracle bytes are verified against SHA-256
22897f93c7c2c8589cf5913b0ce735f1c01ba711c70f55c7a350f7c4b96c0b34,
commit 64c5e8c02fe0394d913ead36e42ef8c1334d2107. The Tekt baseline warns
that set lr.size is ignored; even without set, its two fences enclose the
whole two-row stack rather than their own first/last segments. The pinned
oracle itself wrongly uses inherited size over explicit size in multiline;
that defect is not an acceptance oracle. Unset explicit-size controls,
unequal-height rows and percentage/mixed probes distinguish the healthy
sizing contract from that defect. Source: rules.rs:200-216 omits lr.size;
math_set.rs:170-195 drops it; delimited.rs:193-205 pairs across Linebreak.
Pinned math/lr.rs:25-28 defines size relative to wrapped content;
math/ir/multiline.rs:58-111 splits rows/cells; fenced.rs:63-100 takes the
maximum natural fragment extent, not the complete stacked height. Explicit
precedence is already ratified in the owning delimited L0 and MathLrElem
approval of 2026-09-17. Geometry, row semantics, casts, diagnostics and
morphological presence are language obligations; upstream IR/cache/storage
and output bytes are not. New measurements that lose a row, leak size,
resize non-boundary delimiters or change authored content refute closure.

### Classification

This is an internal parity correction under ADR-0127 continuous flow. Keep
all existing public entities, fields, signatures, defaults, phases and
compatibility. In particular preserve MathLrElem's original body, size and
size_explicit; no eval-to-layout migration or new public contract is needed.
L0 and seals precede code; preserve meaningful RED→GREEN and valid V15/V26.

### Exclusive correction

Before the existing block sequence/grid decision, consume only the private
optional lr multiline-node view delegated to
`00_nucleo/prompts/core/compiler/math/layout/delimited.md`. Once expanded,
use the existing grid/spacing/concatenation paths and preserve markers and
neighbor order. Unchanged sequences and inline composition keep their
previous route. Do not implement fence geometry or sizing in this owner.
This bounded lr expansion supersedes only the earlier unchanged grid-choice
clause for hidden lr markers; all other source/class/spacing rules remain.

## Math argument morphology parity (2026-12-07)

Measurement (base commit `72ca50f2c61e5629990c87a1856b30e87930822a`, clean tree, release binary SHA-256 `bd8a5871bf1e5e257e15e5329eb04a4bb3eb9c25ef024bb8369a6b60629e53ed`; pinned vanilla `a6dcd82927b2a44bb089bc9151e29566e84e7d5a`, SHA-256 `e36333ee02be2066646ad632996d92468af9a60b834c6e518ce00ccf3221bb3b`): vanilla's math layout never draws a space element; it keeps it only as a candidate gap between two non-ignorable items and uses it only when one of them is a spaced item (`lab/typst-original/crates/typst-library/src/math/ir/resolve.rs:161–162`, `lab/typst-original/crates/typst-library/src/math/ir/process.rs:156–162`, `:231–240`, `:312–313`). Math bodies now carry their spaces (`00_nucleo/prompts/core/compiler/eval/math/expression.md`, same section). At base a space element in a math sequence (only from embedded content such as `#[ ]`) was an ordinary node with its own gaps, so `$"ab" #[ ] "cd"$` was wider than vanilla (measured `cd` start 28.92pt versus 25.27pt, page width 200pt); a first trial that dropped spaces only in the linear sequence view left them in alignment rows, delimited groups and empty trailing rows and regressed renders (`mathml-multiline-matrix-spacing`, `math-call-non-func-spacing`, `math-multiline-multiple-trailing-linebreaks`). A second trial that recognized only bare spaces regressed `math-call-non-func-spacing` and `math-glyph-show-rule`: under `#show "+": set text(orange)`, `$ 1 + 1 = +2 $` laid out `1+1=` as one tight word (measured `1+1=` from 70.97pt to 107.03pt, versus separate glyphs from 73.41pt in base and vanilla), because text show-rule capture wraps each math child, spaces included.

What must hold: `without_math_spaces` gives the layout view of an equation body: every math sequence, at any depth, without its space elements (from a source space or a newline, including a space that text show-rule capture wrapped in a recipe, location or realized node), a sequence left with one node becoming that node and an empty one becoming empty content, as the evaluator built such bodies before spaces were kept. Markup sequences inside math (content blocks) keep their spaces, and the linear sequence preparation is otherwise unchanged, so the spaced-item text-space fallback of `00_nucleo/prompts/core/compiler/math/layout/spacing.md` is unchanged. This qualifies the earlier sentence “Do not modify author nodes, remove explicit spaces or use extractable text as geometry”: the author nodes stay intact, and only the transient layout view omits math space elements. Not changed, with evidence: vanilla applies the spaced-item fallback only when a space was present (`process.rs:231–240`), whereas Tekt applies it next to every spaced item (`$"ab""cd"$` has a gap in Tekt and none in vanilla); that remains a limitation of `spacing.md`.

Re-verified at base commit `1633ff9adf3d9c53a31275138094fcb938c6bd10` (clean tree, release binary SHA-256 `431fb775fc8933efe18cd2d4bfae08e7dae77076f413f24ee5b6c56a2cf9b3a3`) against the uncommitted working tree of this package: of the 743 sections of `math/*.typ`, `styling/show*.typ`, `foundations/repr.typ`, `model/outline.typ` and every suite file with math and `repr` or `.fields()`, compiled with the suite preamble, the 602 that compiled at base compile with the same page count and the same 72 dpi grayscale `pdftoppm` raster.

Approved on 2026-12-07 (“Sim, continuar”): vanilla-parity correction of math morphology without a pipeline phase change.

## Line breaks in inline and nested math (2026-12-18)

**What must hold.** A nested math sequence with a line break is laid out in rows in inline equations as in block equations, with its baseline on the bottom edge of its rows; a nested sequence with `&` and no line break keeps its previous layout. Transport for the line-break package; behaviour and measurement in `00_nucleo/prompts/core/compiler/math/layout/grid_composition.md` (section “Line breaks in inline and nested math”, 2026-12-18).

Provenance: base commit `1d70d7d84c` (clean tree); crystalline release product binary SHA-256 `8fab574e2eaf9e838cb02475debeb5a4a1f85301954bb699d4db373e540b623a`, built from the working tree later committed as `1d70d7d84c` with identical code (only the L0 text and the lineage hash header differ); pinned vanilla `lab/typst-original/target/release/typst` (SHA-256 `e36333ee02be2066646ad632996d92468af9a60b834c6e518ce00ccf3221bb3b`); rendered on 2026-12-18 between 19:55 and 20:20 (UTC−3) at 10pt on a 120pt-wide page.

Approved on 2026-12-18 (“Seguir para o pacote B”): vanilla-parity correction of the line breaks of equations, without a pipeline phase change; reviewed and approved by the user on 2026-12-18 (“Sim, aprovo”).


## Source spaces beside spaced items (2026-12-18)

Measurement and source: `00_nucleo/prompts/core/compiler/math/layout/spacing.md`, same section. What must hold: `without_math_spaces` keeps one space element between two material items of a math sequence when either may be spaced (Fence class, a bare pipe, or non-math content as that section defines it) and neither is an alignment point or a line break, whether the source gave a space or a newline; it still drops leading and trailing spaces and every other space. `layout_sequence` hands each kept space to `compute_gaps` before the item that follows it, keeps it out of the laid-out items, and no longer narrows a text frame that precedes a delimiter: that narrowing only cancelled the gap the base always inserted there. This replaces the limitation recorded at the end of “Math argument morphology parity (2026-12-07)”: the spaced-item fallback now needs a source space, as in vanilla.

Provenance: base commit `7b6f13ad6c` (clean tree); crystalline release product binary SHA-256 `d63ebea42fb98b754b6349c4aaadcc6c5003f7717fc89bf3d2e6bd65d43fd031`, built from the working tree later committed as `7b6f13ad6c` with identical code (only the L0 text and the lineage hash header differ); pinned vanilla `lab/typst-original/target/release/typst` (SHA-256 `e36333ee02be2066646ad632996d92468af9a60b834c6e518ce00ccf3221bb3b`); rendered on 2026-12-18 between 20:45 and 22:30 (UTC−3) at 11pt on pages of automatic size, positions read with `pdftotext -bbox` and widths with `pdfinfo`.

Approved on 2026-12-18 (“Pacote C”): vanilla-parity correction of the spacing beside spaced math items, without a pipeline phase change; reviewed and approved by the user on 2026-12-18 (“Sim, aprovo”).

## Sequence parts for inline fragments (2026-12-22)

Under `00_nucleo/prompts/core/compiler/math/layout/mod.md` (“Inline fragments (2026-12-22)”): the one-row branch of `layout_sequence` is split into building the boxes, the gaps and the effective classes of the row and concatenating them, so that the inline fragments are read from the same boxes and gaps the equation is laid out with. The layout of a sequence does not change.

Approved on 2026-12-22 (“P completo”): vanilla-parity correction of line breaks inside inline equations, without a pipeline phase change; reviewed and approved by the user on 2026-12-23 (“Sim, aprovo”).

## Row atoms inside parentheses (2026-12-23)

Under `00_nucleo/prompts/core/compiler/math/layout/mod.md` (“Inline fragments inside parentheses (2026-12-23)”): the inline fragments are read from the atoms of the row, where a fenced group contributes its delimiters and the atoms of its body.

Approved on 2026-12-23 (“Sim, fazer P3”): vanilla-parity correction of line breaks inside parentheses of inline equations, without a pipeline phase change; reviewed and approved by the user on 2026-12-23 (“Sim, aprovo”).

## Math content outside equations (2026-12-23)

**What must hold.** The removal of math spaces does not descend into the body of a box, which is laid out outside math and keeps its spaces (vanilla `x y` in `#box($x y$.body)` inside an equation; the product drew `xy`). The measurement is in `00_nucleo/prompts/core/compiler/layout/equation.md` (section “Math content outside equations (2026-12-23)”).

Approved on 2026-12-23 (“Seguir para o box com math solta (F)”): vanilla-parity correction of math content laid out outside equations, without a pipeline phase change; reviewed and approved by the user on 2026-12-23 (“Sim, aprovo”).

## Images in a sequence (2026-12-25)

**Measurement.** Measured 2026-12-25 on `2bbd19651b` (clean tree) against the
pinned vanilla (`e36333ee02be2066…`), on a 160pt page with 10pt text. A sequence moves every positioned
item along its row except images, which stay at the start of the formula.

**Classification.** Language: what the document shows (ADR-0107). Parity
correction, continuous flow (ADR-0127).

**What must hold.** An image and its clip rectangle move with the rest of the
row.

Prepared on 2026-12-25; reviewed and approved by the user on 2026-12-25 (“Sim, aprovo”).

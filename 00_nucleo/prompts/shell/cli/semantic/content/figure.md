# L0 — Shell CLI semantic content projection: figure, caption and outline entry
Hash do Código: 61515bba

**Layer:** L2
**Exclusive consumer:** `02_shell/src/cli/semantic/content/figure.rs`


Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/caption-projection.toml sha256:b57c37587932a65caedce0b0df5691463ad336b90126a978ea88a7c369432738

## Ownership and boundary

This owner holds the field projections of the figure arms: `figure`, `caption`, `outline_entry` and the private `figure_caption_to_semantic`, with the `v16_walk_entry_serialization_tests` and `caption_shape_tests` regressions. The dispatch (`content_to_semantic`'s exhaustive `match`) stays with `00_nucleo/prompts/shell/cli/semantic/content.md`; this unit receives each arm as a free function with the `Fields` accumulator and keeps every clause below with its original wording and evidence. No behavior change.

## Legacy figure projection

- Figure: body, alt null, placement null, scope column, kind (default image), caption, supplement, numbering 1, gap 0.65em, outlined true and its kind-specific counter repr. Caption includes separator content `: `, body, kind, supplement, numbering and counter. Preserve the existing Figure/Table/Listing supplement selection.

## OutlineEntry and FigureCaption legacy projection

### Evidence

`tekt-v16-introspect-walk-2026-10-16/{before,shell-before}.json.gz` retains
HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, uncommitted tree/UTC/hashes/diffstat/
sources and historical vanilla `9f2b6e871`. body(), bare/where index/order and
embedded state/counter reads were correct. Query --field level returned [] for
a direct entry and [1] mixed instead of [1] and [1,1]. `cli.rs:1121` filters
missing fields; `content_to_semantic:1185–1400` lacked OutlineEntry and its body
fallback lacked level/element/fill. Synthesized Some snapshots already contained
them. This is presentation omission, not new index-cardinality loss.

`tekt-v16-figure-casts-2026-10-17/{caption-shape-before.json,caption-after.json}`
retains sources/UTC/binaries, HEAD/tree from validation-result.json and historical
pin `9f2b6e8715237cb086899a42873660fe744622e8`. Caption's carrier existed but CLI
emitted only func:figure.caption; body/getters/fields were absent. json.encode
shared the defect; kind metadata rejected the valid caption function. Upstream
`model/figure.rs:510` makes caption Locatable; `:511–594` declares public
position/separator/body plus synthesized kind/supplement/numbering/counter and
internal figure_location. The pre-existing element-function approval is retained
in the archived prompt; it does not authorize synthesizing these data here.

### Contracts and acceptance

Only add the legacy `Content::OutlineEntry(entry)` projection: level as
`entry.level as i64` (the domain getter's representation), element via
`content_to_semantic(&entry.element)`, fill recursively for Some, Null for None.
Keep func `entry`, field order level/element/fill, existing Source/Located/Label
transparency, JSON/YAML and --field/--one. Do not invent an L1 snapshot to bypass
this omission. Some snapshots, even empty or with a different level, remain exact
and receive no fallback defaults. Nested serialization keeps its converter;
other families' complete fields are not certified.

Co-located tests precede the branch: raw values/wrappers with morphological body
and fill:none; query LocatedContent(None) with label/--field level, JSON/YAML and
--one; Some(empty)/Some(different level) controls. Functional RED must fail the
first two while Some stays green. Repeat all nine historical CLI probes without
relaxing expectations, including query field/embedded data. External API, structs,
parser, flags/defaults, phases and snapshot policy remain unchanged. The original
batch limited resealing to this additional pair (ten total owners), required
build/workspace/fmt/strict Clippy/Rustdoc/lineage/reverse lineage/differential
SARIF under 12 GiB, zero swap, one job, prescribed seven V19 and three existing
message adjustments and six V16 removals, and prohibited suppressing this
consumer's three pre-existing V16, new V20, commit, push or release. Those are
historical batch limits, not claims of newly executed validation.

Map FigureCaption to public func `caption`; project known getter fields
position, separator, body in declaration order with recursive value_to_semantic.
Do not call figure_caption_to_semantic, which synthesizes Figure defaults under
a different contract. Preserve legacy Figure and Some snapshots; JSON/YAML share
projection and no L1 validation is duplicated. Internal parity correction uses
continuous ADR-0127, no public field/trait/signature, phase, mode or default.
Require L0 before tests/code, real RED for getters/metadata/encoder/CLI, GREEN and
external corpus without weakened body/name expectations; all batch gates under
12 GiB, zero swap, one job, owner-only resealing after V15/V26. The caption
follow-ups recorded as FG1/SY1 in follow-ups.md remain incomplete; no pending API
is authorized here.

## Approved Figure/Grid occurrence amendment (2026-10-19)

### Evidence before specification

Baseline `731f0ffdf4c7c152f590551e72ff63f7bd85ef85` preserves the measured proposal in `lab/results/v16-corrections-2026-10-19/figure-kind/review.md`, its `agents/contracts/design.md`, semantic partition, independent audit and counter receipts. The fixed oracle is commit `bd5ebec285505889e8ff1d4f68804ab147a699f3`, tree `cac836c07e4dec2a89219370428292393a3216b5`. Constructor string kind loses function identity; constructor inference precedes occurrence styles; separated Grid fields lose source order. Typed identity, lexical presence, field traversal and counter results are language semantics/morphology. The chosen Rust carriers are implementation mechanics. The owner explicitly approved the linked public fields, contracts, phases and compatibility changes on 2026-10-19 under ADR-0127; this amendment materializes that bounded decision.

### Exclusive contract

Figure semantic projection uses L1 get_field for typed lexical/resolved kind and supplement; raw omitted fields remain absent. Do not infer kinds/default supplements during serialization and never turn Name("table") into native table by text. Prepared values use exact L1 projection. Audit legacy fixture intent and retain existing unrelated semantic-tree defaults as explicit uncertified debt. Caption omission/presence, synthesized position/separator/default locale and full serialization parity remain outside this amendment.

### Acceptance and limits

Preserve all unrelated prior obligations and nucleus pins. This amendment supersedes only conflicting Figure/Grid clauses stated above. Require independent semantic RED→GREEN, exhaustive decision extension builds, existing workspace/build/tests/all-targets/Clippy/Rustdoc/fmt, canonical paths, strict forward/reverse lineage and valid V15/V26 before scoped resealing. No suppression, severity downgrade, weakened assertion or global hash repair. The bounded package does not certify full Figure/Grid parity: standalone HTML rendering, complete caption synthesis, supplement-dependent selector preview, external Dynamic enumeration, Grid footer phase and complex Table supplemental target order remain visible debt.

## Approved issue8890 Figure placement — 2026-10-31

### Measurement before decision

`lab/results/construction/diagnostics/issue-8890-2026-10-31/{analysis.json,svg-geometry.json,report.md}` preserves the exact HEAD3c6b0ce7, UTC, clean/dirty state, pinned vanilla64c5e8c0 executable/source/inputs and PDF/SVG measurements. Original Figure placement is rejected in Tekt at stdlib/figure_image.rs:342-360; vanilla loses D after deferring the float. The supported Place control preserves A–E but puts its float on page3 after continuation text, so it does not certify the original trigger. Current source/owner bytes and concurrent dirty state before this amendment are preserved under `lab/results/construction/diagnostics/issue-8890-placement-2026-10-31/before/` and before.json. Geometry/presence/positions are language; queue/carrier mechanics need not copy vanilla.

The user explicitly approved the concrete public-contract proposal with “Aprovo” in this chat; approval.json binds its exact scope. This satisfies ADR-0127 for FigurePlacement and the two public fields only, with existing layout phase/default in-flow behavior retained. The prior placement scope-out is superseded only for this approved subset.

### Exclusive responsibility

Migrate only existing Figure fixture literals/destructures for the approved two-field addition: absent placement/resolved_placement for all legacy in-flow inputs. Preserve every prior expected language result and all unrelated implementation. No behavior redesign is authorized in this owner.

### Gates and limits

L0 and scoped reseal precede real RED, code and GREEN; valid V15/V26 precede repairs. Preserve all other ownership, previous clauses/ratifications and concurrent changes. Use only /dev/shm/typst-crystalline-8890-materialization-target for this amendment's compilation/test temporaries, one job, 12GiB virtual ceiling and zero swap. This target supersedes older task-specific target paths only for the present amendment. Record state/hash/UTC around every measurement. Revalidate original and link PDF/SVG, controls and finite progress with all A–E once; page count itself is not an oracle for a known vanilla defect. No new phase/default/compatibility change beyond the approved fields. Do not suppress lint, weaken tests, copy upstream defects, commit or claim global qualification from scoped checks.

## Atomization (ADR-0109)

Owner of `02_shell/src/cli/semantic/content/figure.rs`, split from `00_nucleo/prompts/shell/cli/semantic/content.md`. The legacy Figure caption (`figure_caption_to_semantic`) and the FigureCaption getter projection stay separate, as the contracts above require.

Approved on 2026-12-03 (“Faça os itens 1 e 2”): ADR-0109 atomization of the content projection.

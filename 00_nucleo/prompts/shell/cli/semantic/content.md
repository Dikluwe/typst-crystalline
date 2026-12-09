# L0 — Shell CLI semantic content projection
Hash do Código: 724864a8

**Layer:** L2
**Exclusive consumer:** `02_shell/src/cli/semantic/content.rs`

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/content/source-origin.toml sha256:059eb35863a413593c98fb7195a521e3d019dadf461433e9c42422218be89065
- 00_nucleo/prompts/_nuclei/introspection/content-snapshot.toml sha256:d9b2ab50748dec1246d8a55c0b702fa2ee5e23dd737bedf3689e6c9f0297ac29

## Ownership and boundary

This owner holds the dispatch of the projection of `Content` into `SemanticValue`: `content_to_semantic` (a lean exhaustive `match` whose arms delegate to the family units listed under Atomization), `content_semantic_func_name`, the shared `Fields` accumulator type, and the cross-family end-to-end serialization regressions (`content_serialization_regressions`, `v16_e_serialization_tests`) that exercise them through `serialize_eval` and `serialize_query`. This prompt was split out of `00_nucleo/prompts/shell/cli.md` by the atomization below; the root owner keeps the command tree, parsing, intent dispatch and the clauses that span units. Clauses moved here keep their wording and their evidence; the family clauses (inline text, math, table, figure, structure) now live in the family prompts.

## Snapshot and legacy projection

LocatedContent with fields present uses its authoritative ordered snapshot recursively, adding func with the element's public name. It must not synthesize extra render fields, fall back field-by-field, leak selector metadata as an explicit label, or serialize locations. Absent snapshots and raw Content use the existing legacy public projection; an incomplete legacy fallback is not a promise to expose every element's complete language fields.

Legacy Content projection preserves func and its public recursive fields. Label wrappers add the public label notation only to the projected object. Important cases:


- Text (with Strong, Emph, Raw and SmartQuote): `content/text.md`.
- Sequence/MathSeq, Paragraph/SmallCaps, ordinary Styled, Heading, Shape, Metadata and Quote: `content/structure.md`.
- Figure, caption and outline entry: `content/figure.md`.
- Equation, MathAttach and math leaves: `content/math.md`.
- Table cell: `content/table.md`.

The pinned content-snapshot and math-slot nuclei remain authoritative; this prompt must not weaken them to bless legacy fallback gaps.

## Exhaustive content projection boundaries

At clean HEAD `5e1a01066b9eef0eb3c478e8b49e15e1da15b0b9`, inspected on
2026-10-19, `02_shell/src/cli.rs:1152-1177` returns through Source, ShowRecipe,
Located and Realized before processing Label. Its legacy field dispatch at
`:1178-1418` preserves specialized fields and otherwise probes only `body`.
The name projection at `:1421-1446` overrides selected public names and delegates
the remainder to core. `01_core/src/entities/content/fields.rs:156-265,316-429`
and the delegated getters show that a stored Rust body is not sufficient to
expose a public body. Transform's getter at `elements/transform.rs:101-105`
withholds even body for Matrix; Dynamic delegates the field inquiry. These are
source observations, not new upstream parity measurements. The audit and
preservation matrix live in
`lab/results/v16-corrections-2026-10-19/batch-e/agents/serialization/`.

Preserve these language projections with nominal exhaustive Content patterns:
the initial dispatch returns through the same four carriers (Realized uses
visual, never original), while every named ordinary variant continues to Label
handling or field projection. Label appends its notation after its body's
projected fields; no carrier metadata or recipe execution is introduced.

In the legacy field decision, retain every specialized branch. The residual
body-probe class is Boxed, Block, Transform, MathStretch, MathLr, MathUnderbrace,
MathUnderbracket, MathUnderparen, MathUndershell, PdfArtifact and Dynamic. Keep
the optional `get_field("body")` lookup and recursive value conversion, including
Transform Matrix's absence and Dynamic's conditional presence. Explicitly name
the remaining func-only variants and separately identify the already-handled
Source/ShowRecipe/Located/Realized/Label cases. Do not infer fields from Rust
members, enumerate all language fields, add panics, or claim completeness for
legacy omissions. A newly exposed promised field requires its own measured
correction; it is not silently ratified as absent by this classification.

Canonical naming retains its current overrides, exhaustive ShapeKind decision,
and core `elem_name()` delegation for explicitly named remaining variants.
Transform's operation-sensitive names and Styled's constructor-heading identity
remain core-owned. No shell-owned duplicate name catalogue is authorized.
Pinned upstream `bd5ebec285505889e8ff1d4f68804ab147a699f3` declares required
Styled child/styles at `lab/typst-original/crates/typst-library/src/foundations/content/mod.rs:759-768`;
`:584-591,710-719` serialize known fields. The current-pin JSON/YAML controls
`serialize-styled-json` and `serialize-styled-yaml` in the language agent's
`supplement-receipt.json` confirm this morphology. This corrects only the earlier
summary saying `Styled: body`; ordinary Styled remains child/styles.

Some snapshots, including empty and deliberately different known fields, remain
authoritative and bypass all legacy fields. Preserve Empty, Raw, matrix, cell,
caption, entry and typed attachment-slot contracts above. Regressions must cover
nested carriers, Label ordering, Realized visual/original distinction, residual
body and func-only examples, conditional Transform body, canonical names,
snapshot presence, JSON/YAML projection, query field filtering, cardinality
before field lookup and exact missing-field diagnostics. Existing morphology
tests remain required. Compiler-negative probes must independently identify each
of these three decisions. In disposable complete workspace copies, remove the
positive Source arm from the initial carrier decision and from the function-name
decision, and remove the positive Raw arm from the legacy field decision. Each
baseline wildcard must absorb its omission; each repaired nominal complement
must produce a primary E0004 at that exact decision. Preserve the exact original
and mutated sources and independently audit spans. This paired omission proves
the local exhaustiveness brake without changing the productive enum or API;
it is not a compiled new-variant experiment across the shell's core dependency.
Functional preservation tests are expected to pass before and after this
behavior-preserving correction.

The explicit classification is mechanical; its acceptance preserves language
morphology and diagnostics under ADR-0107/0108. A variant whose getter or public
name contradicts its class refutes that classification. This is continuous
ADR-0127 flow, with no public signature, mode/default, phase or compatibility
change. Ownership remains 1:1; the constructor correction below adds its shared nucleus pin.

## Empty content

Empty is sequence with empty children, including nesting, in JSON/YAML/query.
Canonical function-name projection traverses Source/ShowRecipe/Located/Realized
also for LocatedContent with Some snapshots. A present snapshot, even empty,
remains authoritative and gains no render-reconstructed children/text/lang.

## Atomization (ADR-0109)

Owner of `02_shell/src/cli/semantic/content.rs`, split from `00_nucleo/prompts/shell/cli.md` with no behavior change; the exhaustive `Content` decisions stay exhaustive and their pinned nuclei move with the clauses they serve.

Approved on 2026-12-03 (“vamos atomizar o cli”; “Sim, confirmo”): ADR-0109 atomization of the L2 CLI.

`content_to_semantic` stays a lean exhaustive `match` in `content.rs`; each field-bearing arm delegates to a free function in one family unit, each with its own L0 and exclusive owner:

- `02_shell/src/cli/semantic/content/text.rs` (`content/text.md`): Text, Strong, Emph, Raw and SmartQuote.
- `02_shell/src/cli/semantic/content/math.rs` (`content/math.md`): Equation, the equation constructor, MathMatrix, MathAttach and the math leaves.
- `02_shell/src/cli/semantic/content/table.rs` (`content/table.md`): TableCell.
- `02_shell/src/cli/semantic/content/figure.rs` (`content/figure.md`): Figure, FigureCaption and OutlineEntry.
- `02_shell/src/cli/semantic/content/structure.rs` (`content/structure.md`): Sequence, Par, SmallCaps, Heading, Title, Shape, Metadata, Quote, Styled and the residual body probe.

Variants without a legacy field projection stay in the dispatch's func-only arm. Family functions use `pub(super)` visibility and no dynamic dispatch; no `_ =>` arm over `Content` is introduced.

Approved on 2026-12-03 (“Faça os itens 1 e 2”): ADR-0109 atomization of the content projection.

## Locatable elements parity (2026-12-04)

See the measurement and evidence in
`00_nucleo/prompts/core/compiler/introspect/locatable.md` (same section).

Evidence: at HEAD `typst query q.typ link` printed `[{"func":"link"}]`
(vanilla adds `dest` and `body`); list, enum and terms printed no
`children`.

Decided behavior: the projection adds the key fields of the newly locatable
elements: `dest`/`body` (link), `target`/`supplement` (ref), `body`
(decorations, footnote, highlight), `note` (footnote.entry) and `children`
(list, enum, terms). Vanilla's synthesized defaults are not reproduced; the
CLI output keeps its shape for every other element.

The element name of a footnote entry is `entry`, as vanilla prints it
(measured: vanilla `[{"func":"entry",...}]`, crystalline
`[{"func":"footnote.entry",...}]` before this change); the selector stays
`footnote.entry`.

Approved on 2026-12-04 (“Sim, corrija”): vanilla-parity correction of locatable elements.

## Spacing, smallcaps and bibliography parity (2026-12-08)

This owner only follows the new `all: Option<bool>` field of `Content::SmallCaps`: read-only matches bind the body and ignore the field; any reconstruction keeps the same `all`.

Approved on 2026-12-08 (“Sim, continuar”): vanilla-parity correction without a pipeline phase change.

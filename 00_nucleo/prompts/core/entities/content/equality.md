# L0 — entities/content/equality
Hash do Código: 976c8ef5


**Layer:** L1
**Exclusive consumer:** `01_core/src/entities/content/equality.rs`
**Governance:** ADR-0107, ADR-0129, ADR-0130.

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/content/source-origin.toml sha256:059eb35863a413593c98fb7195a521e3d019dadf461433e9c42422218be89065
- 00_nucleo/prompts/_nuclei/content/symbol-identity.toml sha256:5060f0989415e92d54eab2a82afd84ba11472aef635d15830f9fb6ee3469aea9


## Contract

Own `PartialEq` and `Eq` for the closed `Content` algebra. Preserve all existing
distinctions and intentional equivalences, including
`Space == SpaceFromNewline`. Rust hashing is owned independently by
`00_nucleo/prompts/core/entities/content/rust_hash.md`; language morphology is owned separately.

## Acceptance

Existing equality and representation tests pass; matches remain static and the
module contains simultaneous verification.


## Realization with one evaluation

Language equality projects body/visual; equality does not identify occurrences.
Located identities do not change morphological ==.

## Ratified source transparency

### Evidence and approval

`lab/results/construction/diagnostics/table-origens-d08b3c2-2026-10-07/baseline.json.gz`
records HEAD, working tree, UTC, sources, argv, and binaries against historical
pin `9f2b6e8715237cb086899a42873660fe744622e8`. This unit's existing
ShowRecipe/Located/Realized branches supply the corresponding transparent
operation; Source must not leak as an observable element. The exact Source contract remains `lab/history/construction/records/00_nucleo/materialization/table-origens-d08b3c2-2026-10-07/contract.md`.
Human approval `confirmo` on 2026-10-07 is recorded in the final
`lab/history/construction/records/00_nucleo/materialization/table-origens-d08b3c2-2026-10-07.md`.

### Contract and acceptance

Source is transparent in this projection and delegates to body; it exposes no
span as language identity and executes no recipes. Segmentation preserves
origin per segment where applicable. Keep exclusive ownership and static
dispatch, with no I/O, new signature/trait/flag, or eval/layout phase change.
The C2/C/macro tests and measurements, builds, and lineage are required before
certification. The historical pin does not certify the current upstream pin.

## Closed Content pair relation

### Measurement before classification

Baseline HEAD `4382891f0d5f0839669597cb5c90a98f24cfb8bd`, clean productive
source, UTC, complete bytes/SHA-256 and120 current Content variants are archived
in `lab/results/v16-corrections-2026-10-19/batch-g/agents/core/source-before.json.gz`
and audit.json. The measured `equality.rs:11–211` mixed heterogeneous inequality,
three documented historical mechanical exceptions and four additional same-kind
omissions under one false wildcard. The audited entity owners do not require
HtmlElem/HtmlFrame/Title/ContextBlock always false.

The immutable actual expression probes in
`lab/results/v16-corrections-2026-10-19/batch-g/agents/core/equality-probes/receipt.json`
SHA-256 `c03c9e8653b09d21fe0cd55ada2a920e6820b2efcf5a06a77454eca896b128a6`
bind29 expressions, UTC, arguments, product build4 and pinned oracle commit
`bd5ebec285505889e8ff1d4f68804ab147a699f3`, tree
`cac836c07e4dec2a89219370428292393a3216b5`, binary SHA-256
`9b2373155e9c05bbb0daf5755bf4be88a11e64bd6b4f8b376648fa27303373b9`.
Both binaries and productive sources were unchanged through measurement.
Title/Frame/HTML aliases and equal bodies are equal in the pinned language and
unequal in the measured product. HTML tag/body differences, omitted/empty attrs
and Unset/None/Content body distinctions remain unequal. Opposite attrs order
is unequal at root and nested Sequence/Title/Block/Frame; this refutes unordered
IndexMap entity equality as a Content policy. Fields/repr differences remain
separate observed debt. Completed Context source/opacity, parenthesized,
nonexecution and actual AB render/query controls are in
`lab/results/v16-corrections-2026-10-19/batch-g/agents/core/context-intent-review.md`.
Its comparison-only language correction belongs exclusively to
`00_nucleo/prompts/core/compiler/eval/operators/equality.md`.

### Owned mechanical policy

The pair relation is closed at its actual equality dispatch. Preserve all
previous same-kind arms, four transparent carriers, Space equivalence and
Dynamic dyn_eq. Metadata/State/StateUpdate have explicit false same-kind
policies; their owner-documented mechanical discrepancy is not language parity.
The heterogeneous false remainder names the complete nominal domain on both
axes and requires compiler review for future variants; no relocated wildcard,
discriminant-only decision or pointer identity substitutes for that review.

HtmlElem compares tag, attrs presence and ordered key/value entries, and
HtmlBody's Unset/None/Content distinction with recursive Content body equality.
Do not delegate attrs to unordered IndexMap PartialEq or alter stored order,
Debug, fields, repr or serialization. HtmlFrame and Title delegate to their
body-carrying entity equality. ContextBlock delegates to its owned id equality;
closure execution/introspection and occurrence allocation are forbidden here.
Language comparison remains with its separate owner; this id rule neither
equates Context emissions nor exposes id/func as linguistic fields.

### Acceptance and limits

Require semantic RED→GREEN for the four newer same-kind omissions, historical
false controls, ordered attrs and tri-state/presence differences, symmetric
unlike kinds and both-direction transparent carriers. Equal content must have
equal hashes at root and inside Sequence/Title/Block/HtmlFrame and internal
carriers. Opposite attrs order remains unequal; unequal values need not have
unequal hashes. Source/Location do not become identity. Independent language
probes retain ==/!=/membership/nested values and separate fields/repr
observations. Structural enum extension must witness the exact pair match for
new-left/old-right, old-left/new-right and new/new alternatives.

This bounded nominal/parity correction follows ADR-0127 continuous flow with
unchanged signatures, entities, defaults and phases. It changes no hash
algorithm/owner or generic traversal. A causal hash violation requires separate
source-backed scope before repair. No unexplained false policy, equality of
language with Rust identity, weakened expectation, suppression or general
Content equality parity claim is authorized.

## Approved batch E integration

Measurement: pre-E inputs and bilateral reflection in
`lab/results/symbol-identity-2026-10-23/{baseline.json,before/receipt.json,additional/receipt.json}`.
The owner approved the native Symbol declaration on 2026-10-23.
Apply the pinned Symbol claims in this consumer’s existing exhaustive projections and match arms.
Preserve the existing unit responsibility and all other variants/effects; no public contract beyond the approved Content addition or phase move.

## Spacing, smallcaps and bibliography parity (2026-12-08)

Two `SmallCaps` are equal only when both `body` and `all` are equal (vanilla field equality, `smallcaps.rs:44-55`). This owner only follows the new `all: Option<bool>` field of `Content::SmallCaps`: read-only matches bind the body and ignore the field; any reconstruction keeps the same `all`.

Approved on 2026-12-08 (“Sim, continuar”): vanilla-parity correction without a pipeline phase change.

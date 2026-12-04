# L0 — Shell CLI semantic content projection: equation and math
Hash do Código: 7200c540

**Layer:** L2
**Exclusive consumer:** `02_shell/src/cli/semantic/content/math.rs`


Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/content/symbol-identity.toml sha256:5060f0989415e92d54eab2a82afd84ba11472aef635d15830f9fb6ee3469aea9
- 00_nucleo/prompts/_nuclei/math-attach-slot-presence.toml sha256:cf64af6ef56faaa1ba19fa32ec6c134dc3f4f16a4a74fde21eca40259cf3b6ba
- 00_nucleo/prompts/_nuclei/math/equation-constructor-origin.toml sha256:947456f05619642c93f67721453e4ad5577557679dbc422a20a48f397ae97ded
- 00_nucleo/prompts/_nuclei/math/matrix-morphology.toml sha256:dced4bcb1e45b09423bb3b9739af4da3cd440d500d6a620e08e13219236d1735

## Ownership and boundary

This owner holds the field projections of the equation and math arms: `equation`, `equation_constructor`, `is_equation_constructor_content`, `matrix`, `symbol_text` and `attach`, with the `matrix_morphology_tests` regression. The dispatch (`content_to_semantic`'s exhaustive `match`) stays with `00_nucleo/prompts/shell/cli/semantic/content.md`; this unit receives each arm as a free function with the `Fields` accumulator and keeps every clause below with its original wording and evidence. No behavior change.

## Legacy math projection

- Equation: block, numbering null, number-align end + horizon, supplement Equation, alt null and body.
- MathAttach: func attach, base plus public t/b/tl/bl slots. Primary t/b use the corresponding right slot only when Omitted; ExplicitNone blocks fallback and serializes null; Present serializes even empty content. Omitted fields are absent, not null. Do not infer omission from empty content or collapse it with explicit none.
- MathText has func text; MathIdent has func symbol.

## Equation constructor transport serialization

The current-pin constructor and external-Styled observations in the language
receipts above, and upstream Equation's declared fields at
`lab/typst-original/crates/typst-library/src/math/equation.rs:62-131`, distinguish
an option-bearing Equation from an external Styled. The current shell's Styled
branch at baseline `cli.rs:1408-1411` otherwise serializes either as child/styles.

For valid marked equation constructor transport only, use a private structural
classifier following the pinned constructor-origin nucleus; never infer this
class from elem_name. Project known getter fields in order
`block,numbering,number-align,supplement,alt,body` with recursive value conversion.
Do not synthesize omitted defaults or emit constructor metadata, child or styles.
Keep the existing bare Equation legacy branch and its separately scoped default
expansion unchanged; this correction does not certify that branch's full parity.
External/unmarked Styled remains child/styles, even around marked transport.
Some snapshots still bypass legacy projection. Add RED→GREEN controls for known
constructor fields, optional absence, recursive body, JSON/YAML and query fields,
plus opaque external Styled and invalid markers. No new public API or phase.

## Matrix public morphology

### Evidence

`lab/results/construction/diagnostics/matrix-morfologia-2026-10-06/before.json.gz`
records HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, uncommitted tree, UTC,
diff, sources/binaries and historical pin `9f2b6e8715237cb086899a42873660fe744622e8`.
Raw/query Mat emitted `{func:math.matrix}` without rows; getters/methods lost
fields and func-equality was false. Upstream `math/matrix.rs:91–221` declares
properties/rows; Tekt `math_matrix.rs:45–52` retains rows/explicit but default
Element.get_field, absent mat enumeration at `content_methods.rs:151–191` and
body fallback at `cli.rs:1154–1348` lose morphology.

### Contracts and acceptance

MathMatrix serializes func `mat` and only known fields in order
`delim,align,augment,row-gap,column-gap,rows`. Use the domain getter and existing
recursive `value_to_semantic`; preserve text/symbol/sequence cell forms. Getter
padding Empty becomes sequence with children []. No plain_text body conversion
or baked render/default fields. Preserve JSON/YAML, cardinality, Some snapshots
and diagnostics. Require RED→GREEN and bilateral fields/has/at/func, JSON/query,
padding/presence controls, build/lint, and smartquote/related morphology/query
regressions preserved in the archive. Public types/traits/signatures and phase
remain unchanged under continuous ADR-0127. Mat selectors, render, general Styled
and unmeasured elements are not certified.

## Approved batch E integration

Measurement: pre-E inputs and bilateral reflection in
`lab/results/symbol-identity-2026-10-23/{baseline.json,before/receipt.json,additional/receipt.json}`.
The owner approved the native Symbol declaration on 2026-10-23.
Handle Symbol explicitly as a native childless textual leaf in exhaustive complements and existing projections. Preserve the complete Unicode payload and reconstruct the same variant when mapping. Do not silently classify Symbol as a bare equation outside math.
Preserve the existing unit responsibility and all other variants/effects; no public contract beyond the approved Content addition or phase move.

## Atomization (ADR-0109)

Owner of `02_shell/src/cli/semantic/content/math.rs`, split from `00_nucleo/prompts/shell/cli/semantic/content.md`. The private structural classifier `is_equation_constructor_content` moves here; the dispatch calls it from the one guarded `Styled` arm.

Approved on 2026-12-03 (“Faça os itens 1 e 2”): ADR-0109 atomization of the content projection.

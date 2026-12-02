# L0 — stdlib/transforms — geometric transformation constructors
Hash do Código: e1cadab7

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/transform-semantics.toml sha256:6345ad9c825988872fb53b94c574f61e85a7c21074597400c33bd13ae6a3f68d

**Layer:** L1
**Exclusive consumer:** `01_core/src/compiler/stdlib/transforms.rs`

## Evidence before specification

Exclusive L1 consumer `01_core/src/compiler/stdlib/transforms.rs`; earlier matrix-only Move/Rotate/Scale/Skew constructor clauses and positional factor correction are historical. Pinned transform-family receipts in `lab/results/construction/diagnostics/transformacoes-2026-10-14/` before/results/controls/binding-controls/context-controls preserve dirty HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, UTC/stat/source/commands/binary hashes and 9f2b6e871. They refute lost fields/identity/default presence/origin/reflow, Scale x also changing y and early percent/em extraction. Incorrect initial contextual wrapper label is separately archived/corrected. Pinned library transform/typst-layout transforms retain typed family and layout resolution; semantics/syntax/morphology/diagnostics/geometry govern, not enum/macro/measuring mechanics. Historical probes against `9f2b6e8715237cb086899a42873660fe744622e8` retain their original snapshot limits and do not certify later pins. The October reference was `bd5ebec285505889e8ff1d4f68804ab147a699f3`. Read `lab/parity/vanilla.json` for new comparisons. Language semantics, syntax, morphology and observable diagnostics govern acceptance; enum/match/algorithm structure is mechanics. Source inspection is not inferred upstream intent.

`lab/history/construction/records/00_nucleo/materialization/transformacoes-tipadas-2026-10-14/approval-receipt.json` human-approved manifest `960f20a8593874da3f3588281dbefa535e4e0ade8109ae117acbd4f5a038281d` covers typed family/integration implementation/tests, excludes publication. This supersedes conflicting earlier matrix-only/numeric-point/factor-copy/near 90-threshold/origin-scope-out clauses only for four natives; generic Matrix compatibility is separately owned by layout.

## Exclusive current constructor and style contract

Preserve public native_* signature(ctx:&mut EvalContext,args:&Args,world:&dyn World,current_file:FileId)->SourceResult<Value>. Typed carrier is owned by `00_nucleo/prompts/core/entities/elements/transform.md`, not premature matrix reduction. Validate full causal Args occurrences/spans, never select convenient numbers/discard others. Content body required positional, Str/None follow existing public Content casts, numbers not body. Unknown/extra/wrong-type/named-body use measured errors, no identity/zero fallback.

Move named dx/dy accept Rel<Length> Ratio/Length/mixture; omitted defaults not lexical. No Int/Float/Str→points. Rotate optional positional Angle is found by pinned typed search even after body String; named angle rejects. Origin Align2D keeps absent axes, reflow Bool. Scale at most one positional Auto/Ratio/Length sets both axes; named x/y override only respective axis. No positional factor means missing y does not copy named x. Ratio/Length/Auto distinct, numeric/mixed relative-Length invalid. Two Auto construct/reflect successfully; resolution error belongs to layout, not fields inspection. Skew ax/ay only named Angle; origin/reflow as Rotate; do not reject finite near 90 angle through arbitrary threshold, nonfinite geometry validates at resolution without identity fallback.

Effective style/layout defaults: Move 0/0,Rotate 0,Scale 100%/100%,Skew 0/0,Origin center+horizon,ref low false, all distinct from lexical presence. Set uses same casts/bindings without body; Rotate angle positional, Scale factor sets both with per-axis overrides. Origin folds per axis over inherited/default; Set adds no constructor fields. Alias/With preserves native identity/once-only arguments, contextual getters use same schema; set/field access owners updated before code. Eval never resolves em/font/percent/absolute scale or manufactures Styled to conceal author arguments; normal style owner channel remains.

## Acceptance and limits

Reproduce complete query/binding corpus and spans/order/duplicates/aliases/With/set/contextual controls. Fields/func/repr/equality/show/where/encoders agree presence/identity, native errors preserve type/nonfinite/unit distinctions. Layout/strict semantic HTML gates remain separate, no body drop or premature eval layout. Follow ratified L0-first/functional RED→GREEN/valid pins-1:1/restricted reseal/full suites/build/lint; no Rust mechanics/macro/pass-count parity or publication claim.

## Diagnostic catalog migration (ADR-0133)

Batch `batch4`: the errors of the transform constructors are keyed (`ExpectedFound`, `MissingArgument`, `PositionalNamed`, `UnexpectedArgument`, `UnexpectedNamedArgument`). Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

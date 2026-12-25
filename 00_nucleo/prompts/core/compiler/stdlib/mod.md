# L0 — core/compiler/stdlib/mod
Hash do Código: 188be81f

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/eval/call-once.toml sha256:3c1f911b856e019f09d75d07fd14052912e8f0fb6118fceaaac9a7f4a92bfd97
- 00_nucleo/prompts/_nuclei/math/matrix-morphology.toml sha256:dced4bcb1e45b09423bb3b9739af4da3cd440d500d6a620e08e13219236d1735
- 00_nucleo/prompts/_nuclei/selectors/format-native-identity.toml sha256:a933254df6e90a505910759d443fe8b06f2646e2d4a9949bc179326fc9c5c329
- 00_nucleo/prompts/_nuclei/selectors/math-native-bridges.toml sha256:99bae094b60a12dbe90a88c5e32df53c0422584e53097bdad7892943337ca219
- 00_nucleo/prompts/_nuclei/table/declarative-alignment.toml sha256:011aad6ca3199e192d8eb8eecd55d718b4d7ce7097f7987f982cb7a5f12f9a10

Layer: L1
Exclusive consumer: `01_core/src/compiler/stdlib/mod.rs`

## Internal selector conversion linkage

At checkpoint `370d78355bd646d1abead5bcacef215288cc8834`,
`01_core/src/compiler/stdlib/foundations/selector.rs` contains the native-kind
identity map used by construction, while the evaluator adapter has an incomplete
independent map. The measured admission cases and source receipts in
`lab/results/v16-corrections-2026-10-19/batch-c/agents/selectors/` support sharing
that existing pure operation. Add only a direct crate-visible reexport of
`foundations::selector::element_kind_of_native_func`. Keep foundations private,
all external visibility and public signatures unchanged, and put no mapping or
constructor logic in this hub. This internal continuous-flow linkage requires
L0 sealing first, consumer semantic RED→GREEN and existing workspace/path/lineage
gates. It does not resolve the separate native_flush visibility discrepancy.

## Evidence before specification


`01_core/src/compiler/stdlib/mod.rs:212` (pub super) fn errmsg: impl Into<String>) -> SourceResult<Value> {); `01_core/src/compiler/stdlib/mod.rs:221` (pub super) fn expect_no_named) identifies the current owner and its local entrypoints. This is implementation inspection, not a new bilateral parity measurement or an inference of upstream intent. The historical decision evidence and its original snapshot qualifications are retained in `lab/results/construction/diagnostics/sanitization-parser-stdlib-history.md`.



Historical probes against `9f2b6e8715237cb086899a42873660fe744622e8` retain their original snapshot limits and do not certify later pins. The October reference was `bd5ebec285505889e8ff1d4f68804ab147a699f3`. Read `lab/parity/vanilla.json` for new comparisons. Language semantics, syntax, morphology and observable diagnostics govern acceptance; enum/match/algorithm structure is mechanics. Source inspection is not inferred upstream intent.

Equation-where-2026-10-06/before.json.gz preserves dirty HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, UTC/stat/binary hashes/source/pin: Equation public fields/filter/alias/composition/show differ while internal size/unknown/partial/closure reject. Pinned func 433-462/equation 58-170 and existing block/body snapshots support internal bridge, not new public API. matrix-morfologia-2026-10-06/before.json.gz shows missing rows/getters/func identity despite existing carrier, not render proof. imports-ci-2026-10-13/before.json.gz distinguishes unused hub alias from used matrix-local implementation. Native-math candidate-1 strict-details/state receipts isolate items_after_test_module order after otherwise-passed focus matrix; changed final source needs final revalidation, old run is historical.

`lab/results/construction/diagnostics/native-math-catalogue-2026-10-17/` before.json.gz fixes dirty HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, UTC/diff HEAD --stat and protected consumer/L0/config hashes. before-measurement.json.gz is verified reuse, not fresh execution: baseline-reuse.json proves identical source/Tekt binary to 3956 function cases/eight feature profiles.26 math where/kind routes differ against historical 9f2b6e871; before-batch.json.gz has 227 field/exclusion/partial-alias/counter cases with hashes/commands/binaries/outputs. batch-schema.json preserves pinned source blocks/SHA/file:line/Tekt ABI; typst-macros elem.rs:410-421 excludes internal/external field_id, and 26 elem annotations are Mathy/non-Locatable. Public-language form/semantics, not Rust Func equality or intent inferred from rendering.

`lab/results/construction/diagnostics/native-format-catalogue-2026-10-17/` before.json.gz preserves dirty HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, UTC/status/stat/hashes; baseline-reuse.json proves same sources/config/binary as 3956-case/eight-profile prior matrix. before-batch.json.gz measures 144 detailed, before-compat.json.gz 456 name/alias/namespace controls with argv/binaries/outputs. Fifteen remaining where/kind routes differ; shared native_format pointer cannot distinguish five schemas. pinned-schema.json.gz preserves nine upstream declarations/blobs/lines/elem attributes. FuncRepr is pub(crate), as retificacao-func-repr.md refutes old public claim; public-contract-before.json fixes signatures/reexports/structs. This is internal representation/parity, no inferred intention from render.

`lab/results/construction/diagnostics/call-once-2026-10-17/before.json.gz` records HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, dirty tree/UTC/status/diff HEAD --stat/sources/L0/config/hashes;2124 predecessor hashes were checked exactly before baseline. before-probe.json.gz/before-math-probe.json.gz retain bilateral binaries/argv/fixtures/outputs (historical oracle 9f2b6e871 binary `7fa91e57df43593beef70967898d776d69c8f593b1f324ccb552290821c171ea`). Receiver/args repeated, missing methods evaluate panic args before causal error, math.mat duplicates accumulation and empty-array truncate hid it. Local call/collection/context/content/selector/method/invoke paths violate existing call_dispatch once-only contract; pinned-source.json.gz fixes upstream call/methods evidence. Invalid initial reserved-word `or` fixture is retained separately, no call-effect credit; its import panic 101 remains parsing/import debt.

## Exclusive façade contract


Own the stdlib façade: module declarations, explicit reexports, local err/expect_no_named helpers and cfg(test) test-module composition. Preserve established Rust public/internal paths and their specified visibility, with discrepancies explicitly retained below; do not create wrappers, duplicate namespace factories or move algorithms into the hub.

`err` produces one Error diagnostic with a detached span. `expect_no_named` rejects the first unknown named key in insertion order with the existing literal `argumento nomeado inesperado: 'KEY'` and a detached span. These helpers do not replace owner-specific origin-sensitive validation.

The actual native ABIs are the current Func native/Engine interfaces; the historical shortened signature is not an API specification. Per-native casts, diagnostics, return values and World use belong to their owners. Numeric helpers and promotion rules are not implemented here.

Registry composition belongs to `00_nucleo/prompts/core/compiler/stdlib/registry/mod.md`; eval keeps its own façade/call dispatch. Preserve the direct linkage of make_stdlib_with_features, calc_abs, format factory, collection call-span metadata, float/int/version dispatch, array-from-bytes, codec encoders, outline entry operations, spot construction and all existing native reexports. Do not globally register aliases from this façade.

Constructor hubs `00_nucleo/prompts/core/compiler/stdlib/foundations/mod.md`, `00_nucleo/prompts/core/compiler/stdlib/text/mod.md`, `00_nucleo/prompts/core/compiler/stdlib/structural/mod.md` and `00_nucleo/prompts/core/compiler/stdlib/primitives_constructors.md` own only their composition. Production behavior belongs to the respective descendants; the atomized test suite is owned by `00_nucleo/prompts/core/compiler/stdlib/tests/mod.md` and its test owners.

The contract requires the native_flush façade reexport to be pub(crate), not an externally public API. The current public reexport conflicts with that requirement. Keep this obligation explicit; the observed code does not supersede it. No Rust visibility change is made or authorized during sanitation, and the discrepancy remains for a separate contract/code resolution.



Provide direct native_math_equation and native_math_mat bridges with pub(in crate::compiler) to existing eval identity/getter tables; preserve all public exports/namespaces/signatures/factories. No string recognition/validation/schema/wrappers here. Remove only unused crate-internal math_matrix_augment façade alias (matrix child implementation stays, as do MathMatrixOptions/apply_math_matrix_option); its former path-preservation obligation is superseded only for this unused alias.

Propagate 23internal native bridges listed by `00_nucleo/prompts/core/compiler/stdlib/structural/math.md` directly structural→compiler::stdlib, pub(in crate::compiler), before inline test module alongside composition items. Do not resolve native_flush discrepancy or alter other preexisting items/ABI/visibility. Add direct pub(in crate::compiler) html::native_html_frame/pdf::native_pdf_attach/pdf::native_pdf_artifact exports before tests, no duplicate already-public native_html_elem. Crate-only CollectionDispatch/try_dispatch_collection_method_with direct exports preserve previous exports, no logic/wrapper.

## Acceptance and limits

Preserve façade architecture/detached local helper diagnostics/owner-specific origin-sensitive validators/public paths/pins/1:1 ownership. Meaningful consumer RED→GREEN and bilateral Equation public fields/rejections/aliases, matrix fields/has/at/func/JSON/query/padding/presence; retain bare math/render/other-unmeasured/generic Styled exclusions. Internal composition/unused alias/order cleanup changes no runtime/default/phase/public signature or performance; full core/build/Clippy/lineage, no suppression/test expectation deletion. Native_flush public-versus-required-crate discrepancy remains explicit pending contract/code resolution, observed code not supersession.

Apply pinned math-native-bridges invariants with exclusive owner boundaries. Internal table/composition correction follows ADR-0127 continuous flow without external field/trait/signature/compatibility/default/phase change. L0 precedes functional identity-missing RED then GREEN 26 cases/filters/exclusions/With/homonym/non-element helpers; compare complete matrix/aliases preserving unrelated observables (global Crystalline accent/cancel included, no parity credit when absent upstream). where/kind success does not certify getters/synthesis/index/show/layout/counter; counter controls/admission remain separate. Other fifteen format/HTML/PDF routes and callback collision require own investigation, not naming fixes. FG1/RM1/SY1/RG1 retain gates. Ownership/V26 before restricted five-pair reseal; build/full suite/fmt/strict Clippy/Rustdoc/lineage/global no new violation, sequential 12GiB/High10GiB/swap0/jobs1.

Apply pinned format-native-identity nucleus. Native/Format grouping is justified by same payload/ABI for projection/execution, but test every alternative for name/namespace/pointer/Eq/Hash/clone/With/dispatch; inventory/link V19 to tests without suppression, explicitly name new variant in exhaustive matches. No external definition/signature/field/trait/compatibility/default/phase changes, ADR-0127 continuous flow. Before code functional RED via current factories for fifteen cases and real observation against unmarked Native; GREEN full corpus/144 field-call/456 compatibility outside where/kind, public-contract and sizeof before/after. L0/ownership/V26 before restricted eleven-pair reseal; build/workspace/strict Clippy/Rustdoc/fmt/strict-reverse lineage/global no new errors/warnings. Sequential 12GiB/High10GiB/swap0/jobs1. Only where/kind admission closes; full selection/show/query/synthesis/carrier morphology/counter, FG1/RM1/SY1/RG1/V16 retain separate scopes/gates. No old-candidate copying or publication.

Consume pinned call-once invariants. Internal ADR-0127 continuous-flow correction supersedes only conflicting internal-signature/name-compensation restrictions, retaining Tekt extensions, public functions/reexports/structs/traits/fields/default/phase. Functional co-located RED→GREEN for observed receiver/args effects, mutating fallback/error-before-args, where/With/selector/collections/matrix without truncating legitimate effects; hits/misses, spans/occurrences and Value complements. Unhandled preserves receiver and does not execute args callback; count effects, not PDF bytes/Rust Eq/benchmark. Preserve residual diagnostics explicitly. Ownership/V26 before restricted resealing; build/workspace/strict all-target Clippy including unfulfilled expectations/Rustdoc/fmt/strict-reverse V1/V5/V15/V26/global differential SARIF, no new error/config/suppression. Informative V19 retains alternatives matrix and behavioral relation. Sequential 12GiB/High10GiB/swap0/jobs1. No publish/commit/merge/release/global-completion claim.

## Internal Figure cast bridges

The approved Figure/Grid integration at baseline
`731f0ffdf4c7c152f590551e72ff63f7bd85ef85` moves kind preparation into the
compiler realization owner. Its first workspace check records E0603 for access
to the private structural module in
`lab/results/v16-corrections-2026-10-19/figure-kind-implementation/integration-check.log`.
The existing pure `is_known_math_accent` and `is_callable_lr_symbol` classifiers
already own the measured Symbol callable distinction. Expose only these two
functions through crate-private reexports so realization preserves that exact
classification without copying tables or changing external APIs. Structural
modules and classifier algorithms remain unchanged; this hub owns no new domain
logic. Validate existing Symbol diagnostics, workspace compilation, topology,
canonical lineage and the complete Figure acceptance suite.


## Approved declarative Table alignment — 2026-10-29

### Measurement and authorization before decision

readiness-fixes-2026-10-28/table-align-before/receipt.json and
 table-align-extra-before/receipt.json under lab/results/construction/diagnostics/
retain the exact physical12/pinned64c5e8c0 binaries, HEAD, dirty input/diffstat,
UTC, source hashes and bilateral geometry/errors/effect order. The signed review
review-table-column-alignment.md SHA256
1e73466f33e416cb14541575124b16244272079ac336e04159ac89ce1bdef66e
was approved by the human as “Aprovar o contrato proposto”; receipt
lab/results/construction/diagnostics/readiness-fixes-2026-10-28/table-column-alignment-approval.json.
This gate covers exactly TableAlignment and TableElem.align plus the explicit
runtime-none rejection and unsupported-function diagnostic. It adds no other
public signature, Grid field, trait, callback, default mode or phase.

### Exclusive amendment

Directly reexport the compiler-private Table declarative caster/column-selection helpers through structural before inline tests, with no wrapper, parser, layout or public API change.

### Gates and bounded scope

This amendment supersedes only conflicting legacy scalar/None and name-based
Table-set clauses. General Table root reflection including .align remains
unsupported; functions, Grid column arrays, rich paints/insets, multipage spans
and PDF/UA remain negative scope. Require genuine source RED before code, GREEN
for arrays/cycle/auto/presence/aliases/late/local/condition/effects/errors/spans,
header/footer/padding/colspan and hidden/replaced Table/Cell, raw/prepared and
unchanged legacy controls. No relaxation of expected output/tolerance or cache
controls. Rebuild financial original and compare PDF/SVG, words/pages/0.001pt
and independent paint without normalization; compilation does not certify the
whole financial document. Final stable batch requires valid V15/V26, resealed
forward/reverse lineage, full warning-denying lint, twelve gates, historical
1720 flags and both original JPEG resource/timing campaigns under one job,
12GiB/High8GiB/swap0. Keep failures and unrelated readiness debt explicit.


## Selected-symbol accent callability — readiness 2026-10-29

### Measurement before decision

`lab/results/construction/diagnostics/readiness-fixes-2026-10-28/accent-callability-findings6.json`
binds actual release6 source/archive, HEAD 212aed0449150dd296ceea13fc2be665cc5db01a,
uncommitted exact dirty-file stat, UTC and pinned oracle64c5e8c0. The original
14-case receipt's single-letter a is notation in BOTH engines; only the corrected
long-name before6b cohort proves local alias callability. Bare grave/arrow render
symbol+parentheses in Tekt, native accents; qualified and Code Symbol calls reject
Func in Tekt. Long local symbols lose accents/options/arity; beta/string notation
and noncallable Code rejection remain controls. accent-effects-before6/receipt.json
measures one seen.push effect in valid math/native Code controls, with Code Tekt
blocked at callee. No source/font/PDF-byte equality is language acceptance.

Pinned typst-library/src/foundations/symbol.rs:133-137 dispatches selected Symbol
through its accent function; math/accent.rs:212-290 owns strict aliases and the
single-base wrapper. Existing Func::native/with and call_dispatch's With merger
already transport bound arguments, final call span and occurrence order.
This is an internal semantic/morphological parity repair under ADR-0127 continuous
flow, not a public API/default/phase change.

### Exclusive amendment and acceptance

Directly reexport structural::symbol_accent_func with pub(in crate::compiler), before tests. Preserve all existing exports and their visibility. Add no classification, registry entry or algorithm to this facade.

L0 precedes actual functional RED, then implementation/GREEN; preserve old tests,
source-bound bilateral PDF/SVG/error/effect controls, full core/workspace, build,
strict lint/Clippy/rustdoc/fmt and both lineage directions. Validate V15/V26 before
resealing. No completion/performance/JPEG qualification from a finite call fix.

## Approved text gradient package

On 2026-11-24 the owner approved (“Aprovo o pacote”) the scope in
`00_nucleo/diagnostics/text-gradient-fill-package-2026-11-24.pt-BR.md`. Reexport the crate-private self-relative check for set text.
Verify a gradient case that asserts paint and a solid control.

## Grid and table package

Re-export the grid surface helpers to the compiler.

Approved on 2026-11-25 (“Aprovo A–F”): `00_nucleo/diagnostics/grid-package-2026-11-25.pt-BR.md`.

## Layout family package

Re-export the layout declaration helpers to the compiler.

Approved on 2026-11-26 (“Aprovo A–E”): `00_nucleo/diagnostics/layout-package-2026-11-26.pt-BR.md`.

## Grid lines package

Reexport `cell_stroke_value` and `stroke_sides` from layout to the compiler, next to `extract_stroke`.

Approved on 2026-11-30 (“Aprovo A–D”): `00_nucleo/diagnostics/grid-lines-package-2026-11-30.pt-BR.md`.

## Get rules package

Re-export `specified_stroke`, which get rules use to read a stroke the way set rules give it.

Approved on 2026-12-01 (“Aprovo A–D”): `00_nucleo/diagnostics/get-rules-package-2026-12-01.pt-BR.md`.

## Diagnostic catalog migration (ADR-0133)

The shared helpers `err` and `expect_no_named` no longer build Portuguese text: `err` carries its text as an `External` keyed message and `expect_no_named` reports `UnexpectedNamedArgument`. New keyed helpers (`key_diag`, `found_diag`, `unexpected_named_diag`, `missing_arg_diag`, `arity_diags`, `external_diag` and their list forms) let every owner report `ExpectedFound`, `MissingArgument` and `UnexpectedArgument` without text. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

Batch `batch3` (ADR-0133) added the shared diagnostic helpers `positional_named_diag` (`PositionalNamed` with the `TryRemovingName` hint), `duplicate_arg_diag` (`DuplicateArgument`), `found_text_diag` (`ExpectedFound` with the offending value as written) and `context_required_diags` (`ContextRequired` with its two hints), used by the structural stdlib. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

Batch `batch4` removed the helper `err` (no stdlib owner builds text any more) and added `found_length_diags`, which is `found_diag` plus the vanilla hint `a length needs a unit - did you mean {i}pt?` (`TryLengthUnit`) for an integer where a length is accepted. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

Batch `batch5`: the shared helpers `unexpected_key_diag` (`UnexpectedKey`, `UnexpectedKeyValid`) and `negative_diag` (`NegativeUnsupported`) are added. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

The shared helper `message_diag` and `message_diags` turn an already keyed `Message` into diagnostics. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

Batch `batch8` (ADR-0133): `unexpected_keys_diag` renders the singular or plural unexpected-key error (`UnexpectedKeyValid`, `UnexpectedKeysValid`). Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

The valid and unexpected keys of `UnexpectedKey`, `UnexpectedKeyValid` and `UnexpectedKeysValid` are `MessageArg::QuotedAnd` lists, which L2 quotes and joins with the locale's "and" (`conjunction_and`), instead of a text joined in L1. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

Batch `finalE` (2026-12-02), External audit: The `external_diag` and `external_diags` helpers are removed: nothing in L1 raises an error from the compiler's own text through `External` any more. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.


## Value-cast parity (2026-12-04)

**Measurement.** The set rule for `text.font` reaches stdlib text helpers through this module.

Provenance: base commit `9191afc6d`; probes compiled with the pinned vanilla `lab/typst-original/target/release/typst` and the baseline crystalline binary `/dev/shm/pkgA/typst-base`, as listed in `/dev/shm/pkgA/sections.tsv` (upstream suite sections that only crystalline rejects).

**Decided behavior.** `font_family_name` joins the `crate::compiler` re-export of `stdlib::text`.

Approved on 2026-12-04 (“Erros só do cristalino”): vanilla-parity correction of value casts.

## Script-evaluation parity (2026-12-05)

**Measurement.** `native_dictionary` (see `collections/dictionary.md`) must be reachable from `call_dispatch`.

Provenance: base commit `9e1942291` (clean tree); probes compiled each upstream section with the pinned vanilla `lab/typst-original/target/release/typst` and with the crystalline release binary built from that commit (copy `cry0`), then with the binary built from the uncommitted working tree of this package; RED: every `script_evaluation_*` test expression fails on the base binary and holds on vanilla.

**Decided behavior.** `native_dictionary` joins the `collections` re-export list.

Approved on 2026-12-05 (“Continue com os erros só do cristalino”): vanilla-parity correction of script evaluation.

## Prepared element parity (2026-12-07)

The stdlib hub re-exports `prepared_table_fields` for the show-rule argument; no behavior lives here.

Measurement, provenance and the field sets are recorded in `00_nucleo/prompts/core/compiler/eval/rules/apply.md` (same section): vanilla prepares an element before its show rule (`lab/typst-original/crates/typst-realize/src/lib.rs:353–402`, `:540–600`); at base `1417721e0f262903ace6f9f40c07709a237f250b` Tekt passed the bare located node (`01_core/src/compiler/eval/rules/apply.rs:661`).

Approved on 2026-12-07 (“Aprovar e seguir”): vanilla-parity correction of prepared elements in show rules without a pipeline phase change.

## Math argument morphology parity (2026-12-07)

Directly reexport `structural::lr_symbol_pair` with `pub(crate)` beside `is_callable_lr_symbol`, for the math call evaluator (`00_nucleo/prompts/core/compiler/stdlib/structural/math/lr.md`, same section). No wrapper, logic or wider visibility.

Approved on 2026-12-07 (“Sim, continuar”): vanilla-parity correction of math morphology without a pipeline phase change.

## Spacing, smallcaps and bibliography parity (2026-12-08)

Re-exports `text_spacing` from `stdlib/text` to the compiler (shared cast of `text.spacing`).

Approved on 2026-12-08 (“Sim, continuar”): vanilla-parity correction without a pipeline phase change.

## Text option values (2026-12-10)

Re-exports `check_text_options`, `parse_text_lang`, `parse_text_style`, `parse_text_weight` and `reject_leftover` from `stdlib/text` to the compiler.

Approved on 2026-12-10 (“Continue com o próximo pacote de tekt-accepts”): vanilla-parity correction of text option values.

## Option contents (2026-12-11)

**What must hold.** The module re-exports, inside the compiler, `check_numbering_pattern`, `caption_position`, `check_first_line_indent`, `check_justification_limits`, `raw_align` and `math_vec_delim` for the set rules and the math evaluator. `ExpectedFound` and the key diagnostics are unchanged.

Approved on 2026-12-11 (“Continue com o próximo pacote de tekt-accepts”): vanilla-parity correction of option contents; reviewed and approved by the user on 2026-12-11 (“Sim, aprovo”).

## Invalid values at evaluation (2026-12-11)

**What must hold.** `expected_label_diags(span, found)` is `ExpectedFound(label, type)`. For a string it adds the hint of the pinned vanilla (`lab/typst-original/crates/typst-library/src/foundations/cast.rs:345-355`): `TryLabelLiteral(name, repr)` when the string can be written as a label literal, `TryLabelFunction(repr)` otherwise. The module re-exports `check_regex_selector` inside the compiler.

Approved on 2026-12-11 (“Continue com o próximo pacote de tekt-accepts”): vanilla-parity correction of invalid values at evaluation; reviewed and approved by the user on 2026-12-11 (“Sim, aprovo”).

## Raw syntax and theme files (2026-12-17)

**What must hold.** The standard library re-exports `decode_raw_syntax`, `decode_raw_theme`, `raw_syntax_sources` and `raw_theme_source` to the compiler, for `set raw` and the raw layout. The behaviour and the measurement are in `00_nucleo/prompts/core/compiler/stdlib/structural/markup.md` (section of the same date).

Approved on 2026-12-17 (“B1 completo”): vanilla-parity correction of raw syntax and theme files, reversing the earlier refusal of theme files; reviewed and approved by the user on 2026-12-17 (“Sim, aprovo”).

## Float bound and error position of rounding calls (2026-12-17)

**Measurement.** Vanilla converts a rounded float with `convert_float_to_int`, which fails when `f <= i64::MIN as f64 - 1.0 || f >= i64::MAX as f64 + 1.0` (`lab/typst-original/crates/typst-library/src/foundations/int.rs:474-479`); both bounds round to ±2^63 in f64, so the float -2^63 is rejected like 2^63, because an f64 cannot tell it from a smaller literal. `calc.floor`, `calc.ceil`, `calc.trunc` and `calc.quo` return `StrResult`, so "the result is too large" and "cannot apply this operation to a decimal and a float" are reported at the whole call (`lab/typst-original/crates/typst-library/src/foundations/calc.rs:801-863`, `:1210-1240`). At base `float_to_int` (`01_core/src/compiler/stdlib/calc/numeric.rs:126`) accepted [-2^63, 2^63), so `#calc.floor(-9223372036854775809.5)` (upstream `foundations/calc.typ:calc-floor-float-smaller-than-min-int`), `calc.ceil`, `calc.trunc` and `calc.quo` of that value returned `int.min`, and these errors were reported at the argument list. `int()` already rejects the float -2^63 (`00_nucleo/prompts/core/compiler/stdlib/foundations/cast.md`).

**What must hold.** The façade also re-exports `calc_floor`, `calc_ceil`, `calc_trunc` and `calc_quo` for the call-span transport of `00_nucleo/prompts/core/compiler/eval/call_dispatch/arguments.md` (same date).

Provenance: base commit `04099839a1` (clean tree), crystalline release product binary SHA-256 `dc48c4c1b1b3fed5f7896c52bf7abd6b3114be7ad36404a4fa6ab934d80a5a86` (built from the same code before its approval-line reseal) and the pinned vanilla `lab/typst-original/target/release/typst`; 30 probes (session scratchpad `cprobes.txt`) compiled on 2026-12-17, 7 matching vanilla.

Approved on 2026-12-17 (“Siga com o E1”): vanilla-parity correction of the float bound and the error position of `calc.floor`, `calc.ceil`, `calc.trunc` and `calc.quo`, replacing the owner statement of 2026-11-24 that the float -2^63 is accepted, without a pipeline phase change; reviewed and approved by the user on 2026-12-17 (“Sim, aprovo”).

## Text stroke (2026-12-25)

What must hold: `text_stroke` is re-exported to the set rule.

Prepared on 2026-12-25; reviewed and approved by the user on 2026-12-25 (“Sim, aprovo”).

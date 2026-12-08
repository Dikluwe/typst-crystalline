# L0 — compiler/eval/call_dispatch/contextual_calls
Hash do Código: a8f73b40

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/eval/call-once.toml sha256:3c1f911b856e019f09d75d07fd14052912e8f0fb6118fceaaac9a7f4a92bfd97

## Ownership and extraction evidence

Layer L1. Sole productive consumer: `01_core/src/compiler/eval/call_dispatch/contextual_calls.rs`. Internal extraction from call.rs measured at HEAD `ce27af795` with clean tree on 2026-09-30 23:12:44 UTC. No fresh parity/performance measurement.

Extracted logic was in `01_core/src/compiler/eval/call_dispatch/call.rs:317-477` at the stated HEAD: internal behavioral extraction, not a new parity decision.

## Current exclusive contract

Intercept measure/layout in current order only after syntactic callee and typed
native identity recognition. Preserve once-only callee/args evaluation, context
gate/styles/available geometry/spans/errors/fallback and public/default/phase/
compatibility. Receive receiver/callee caches; under same syntax tests use
resolve_callee once, retaining non-native for fallback. Preserve typed fn-pointer
comparison, context gate/dimensions/handlers.

Preserve L1/call_dispatch tests, cargo build and crystalline-lint with valid
ownership/hashes. Extraction implies no performance gain.

## Single-evaluation evidence and boundary

HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, uncommitted tree;
`lab/results/construction/diagnostics/call-once-2026-10-17/before.json.gz`
records UTC/status/git diff HEAD --stat/sources/L0/config/hashes. Exactly2124
preceding hashes were checked before baseline. before-probe.json.gz and
before-math-probe.json.gz retain bilateral binaries/argv/fixtures/output.
Historical vanilla pin `9f2b6e8715237cb086899a42873660fe744622e8`, binary SHA
`7fa91e57df43593beef70967898d776d69c8f593b1f324ccb552290821c171ea`.
calc.abs/array.len/str.from-unicode measure receiver3/args2 versus1/1;
module.measure/layout/within/before/after/func/has/body reach receiver4;
mutating fallback args3 versus1. Missing methods execute argument panic before
causal error. math.mat adds twice; prior array(1,) becomes(1,1,1) versus(1,1),
while empty array masks defect with truncate. call.rs:70–118 loses receiver;
collection_methods.rs:43 evaluates args before recognizing operation; contextual/
content/selector reevaluate AST on fallthrough; method_dispatch.rs:247 discards
args; invoke.rs:66–120 compensates by name. call_dispatch L0 already requires
receiver/args once. pinned-source.json.gz pins upstream call.rs/methods.rs:
interest is language order/effect/diagnostic, not copying Vm/storage/Rust equality.

First fixture declared reserved or as function: invalid, archived in
invalid-fixture-attempt with no call-effect credit. It revealed panic101 on
invalid import, still open for parsing/import owner's causal correction. Valid
baseline replaces only fixture.

### Acceptance and limits

Consume pinned eval/call-once nucleus. Internal mechanics/parity ADR-0127
continuous flow keeps pub fn/pub use/public structs; new parameters/returns/
helpers remain crate/eval-visible, no public trait/field/default/phase. Supersede
only conflicting historical internal-signature/name-compensation restrictions;
keep Tekt extensions.

Co-located functional tests before code: receiver/args effects, mutating fallback,
error before args, where/with/selector/collections preserved, matrix without
truncating legitimate effect. Confirm real RED then GREEN. Compare valid bilateral
cases/controls, every collection method's hits/misses, errors/spans/occurrences/
Value complements. Residual diagnostic debt is not equality. Unhandled dispatch
must retain receiver without running args callback. Count observed effects, not
PDF bytes/Rust Eq/microbenchmark.

Ownership/V26 before restricted batch-owner reseal. Require build/full workspace,
all-targets Clippy -D warnings/-D unfulfilled_lint_expectations, strict Rustdoc,
fmt/V1/V5/V15/V26/reverse/differential SARIF without new error. Uniform V19 stays
informational with alternative matrix/behavior relation; no suppression/config
change. Heavy commands sequential under 12 GiB/High 10 GiB/swap0/jobs1. No publication/
commit/merge/release or global-objective closure claim.

## Diagnostic catalog migration (ADR-0133)

Batch `batch6` (ADR-0133): the diagnostics of this unit (call dispatch, spread, plugin calls, `measure`/`layout`, direction, alignment, duration, length, selector and state methods) are keyed messages, with the vanilla English text measured on the pinned binary; plugin error text is carried as `External`. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Layout feature parity (2026-12-06)

**Measurement.** Vanilla `measure` accepts `width` and `height` as `auto` or a length (`lab/typst-original/crates/typst-library/src/layout/measure.rs:62-75`). The contextual call measured only unbounded.

**Decided behavior.** The `measure` call reads `width` and `height`: `auto` or `none` is unbounded, a length is resolved against the current text size, and any other value is a type error. It calls `measure_content_in_area` (`01_core/src/compiler/eval/call_dispatch/contextual_calls.rs:61`).

Provenance: base commit `66d17ba83` plus the uncommitted layout feature parity package (working tree of 2026-12-06); upstream sections compiled with the standard test preamble against the pinned vanilla `lab/typst-original/target/release/typst` and the crystalline release product binary built from that working tree.

Approved on 2026-12-06 (“Seguir sem fase”): vanilla-parity correction of layout features without a pipeline phase change.

## Measure and position parity (2026-12-07)

**Measured.** Vanilla `measure` lays the content out with a measurement locator linked to the current location (`lab/typst-original/crates/typst-library/src/layout/measure.rs:89-103`), so `context` blocks inside the measured content are realized and their output contributes to the size; the locator picks the matching element closest after the base location (`lab/typst-original/crates/typst-library/src/introspection/introspector.rs:414-421`). Tekt measured an unresolved context block as empty, so `measure(context c.display())` returned zero width.

**Decided behavior.** Before measuring, `resolve_measured_contexts` (`01_core/src/compiler/eval/call_dispatch/contextual_calls.rs:196-253`) evaluates each context block in the measured body with its own style chain, at the location of the nearest matching laid-out block (a recorded `ContextBlockLocation` read), and substitutes its result; nested blocks are resolved the same way up to 64 levels. `measure-counter-width` now reports the vanilla widths. `measure-counter` and `measure-counter-multiple-times` still fail: the stabilization session does not re-execute the outer producer, and selecting it breaks producers that reuse a context block (`03_infra/src/pipeline/context_stabilization.rs:872-875`); that needs a session selection change and is left open.

Provenance: base commit `4d59d1f26` (detached) plus this package's uncommitted changes to `01_core/src/compiler/eval/call_dispatch/contextual_calls.rs`, `01_core/src/compiler/eval/context_reads.rs`, `01_core/src/compiler/eval/rules.rs`, `01_core/src/compiler/layout/measurement.rs` and `01_core/src/compiler/stdlib/layout/page.rs` (working tree of 2026-12-07). Upstream sections compiled with the standard test preamble against the pinned vanilla `a6dcd82927b2a44bb089bc9151e29566e84e7d5a` (binary SHA-256 `e36333ee02be2066646ad632996d92468af9a60b834c6e518ce00ccf3221bb3b`) and the crystalline release product binary built from the base commit and from that working tree.

Approved on 2026-12-07 (“Sim, continuar”): vanilla-parity correction of measure and position introspection without a pipeline phase change.

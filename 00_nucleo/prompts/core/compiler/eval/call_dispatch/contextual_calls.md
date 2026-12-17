# L0 — compiler/eval/call_dispatch/contextual_calls
Hash do Código: 5b933c2a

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

## Layout size and infinite stacks and grids (2026-12-17)

**Measurement.** Base `a8c7d0ba61`, release product binary SHA-256 `d3fd864ab56936a8809cfc0a5dee5783aa46b381f0b4bd06721111dfb3ba2434` built from that commit, pinned vanilla `lab/typst-original/target/release/typst`. `layout(s => repr(s))` at the top of a page gave, vanilla against Crystalline: default page `453.54pt × 700.16pt` against `481.9pt × 728.51pt`; `set page(width: auto)` `float.inf * 1pt × 641.44pt` against `481.9pt × 728.51pt`; `set page(width: auto, height: auto)` infinite on both axes against finite; `set page(paper: "a5")` `319.64pt × 495.39pt` against the A4 size; `set page(margin: 1cm)` agreed. Crystalline resolved the size from fixed margins of `56.69pt`, ignored `auto` dimensions, the paper and a later `margin: auto`. Vanilla lays the page out in a region of its size less its margins, where an `auto` dimension is infinite and the default margin is `2.5/21` of the smaller dimension, or of the A4 width when neither is finite (`lab/typst-original/crates/typst-layout/src/pages/run.rs:105-126`). With infinite sizes, vanilla fails a stack whose size along its axis stays infinite (`lab/typst-original/crates/typst-layout/src/stack.rs:319-321`), a grid cell laid out in an infinite column (`lab/typst-original/crates/typst-layout/src/flow/mod.rs:132-137`) and a grid row of infinite width or height (`lab/typst-original/crates/typst-layout/src/grid/layouter.rs:1474-1480`); Crystalline accepted all of them. Seven upstream sections (`issue-1918-*` in `layout/limits.typ` and `layout/stack.typ`, `issue-3917-grid-with-infinite-width`) failed only in vanilla. This is language behaviour: the value `layout()` passes to its function, which documents compile, and the observable diagnostics.

**What must hold.** The `layout` call passes a dictionary with `width` and `height`, each the page dimension less its two margins along that axis, from the current style chain:
- a page dimension is the length set by `set page(width:)` or `set page(height:)`, or by `paper`, which sets both; an explicit dimension in the same rule wins over the paper; `auto` is infinite; with nothing set it is the A4 dimension;
- a margin side is the length set for it; with nothing set, or after `margin: auto`, it is `2.5/21` of the smaller page dimension, or of the A4 width when neither dimension is finite;
- an infinite dimension stays infinite after its margins; a finite one is never below zero.
- the arithmetic follows vanilla’s length unit, 127 units per point (`lab/typst-original/crates/typst-library/src/layout/abs.rs:266-280`), with a value within `1e-6` of a whole unit taken as that unit, so that the lengths print with vanilla’s digits.
Stack and grid content keeps its call origin through evaluation (`00_nucleo/prompts/core/compiler/eval/call_dispatch/invoke.md` and `00_nucleo/prompts/core/compiler/eval/markup_stream.md`), so their errors are at the call. Lines and polygons already fail at infinite sizes (`00_nucleo/prompts/core/compiler/layout/shape.md`); stacks and grids fail as described in `00_nucleo/prompts/core/compiler/layout/stack.md` and `00_nucleo/prompts/core/compiler/layout/grid.md`, sections of the same date.

**Limits.** The size is still the page region, as before: `layout()` inside a block, box, column or grid cell receives the page size and not the container's, since giving the container's size needs `layout()` to run while laying out, a pipeline phase change outside this package. `flipped: true` does not swap the size, and relative margins and `inside`/`outside` margins are read as the page settings already store them. A grid with no cells and an explicit `rows: auto` has one row in vanilla and fails on an infinite column; crystalline stores it as an absent `rows` and accepts it. A cell whose body is more than one piece of text is reported at the grid, not at its content block, since a sequence keeps no span; a `grid.cell` is reported at its body, not at its call, and an explicit empty one with no span, like a slot vanilla fills.

**After (2026-12-17).** Measured on an uncommitted working tree over `a8c7d0ba61` (the 23 files of this package: the owners and L0s named in this section, `01_core/src/compiler/eval/tests.rs`, `02_shell/locales/{en,pt-BR}.json` and `03_infra/src/pipeline/tests.rs`), release product binary SHA-256 `a7c43ad96986c3f085f665d6b650b451b4bf450038cd8e77a3a37d660da3509b`, pinned vanilla `e36333ee…bb3b`. Of 55 probes (the sizes above, stacks and grids with infinite spacing, columns, gutters and rows, with their diagnostics and text), 49 agree with vanilla in message, position and text, including the printed digits of every size; before, 14 agreed, measured with the release binary SHA-256 `9cafbde2d2916abf90329d4b14a0253c2251f9b0b4897a76d7c3f9ca6bbdd925` of the equation-font package before its approval, whose code differs from `a8c7d0ba61` only in the family name printed by the math-font warning, which no probe reaches. The six left are the limits above (a block container, `flipped`, a `grid.cell` span, an explicit `rows: auto` with no cells) and two horizontal-stack renderings with infinite spacing that differed the same way before. Upstream suite (3,829 sections): `tekt-accepts` 11 → 5, as the six sections named above now fail with vanilla's message and position (`both-error`); `layout-in-page-call` stays visual with its pixel difference from 472 to 204; no other section changed class or pixel difference.

Approved on 2026-12-17 (“O completo”): vanilla-parity correction of the size given to `layout()` and of the errors for stacks and grids of infinite size, without a pipeline phase change; reviewed and approved by the user on 2026-12-17 (“Sim, aprovo”).

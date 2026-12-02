# L0 — compiler/eval/call_dispatch/instance_methods
Hash do Código: fe9be14b

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/eval/call-once.toml sha256:3c1f911b856e019f09d75d07fd14052912e8f0fb6118fceaaac9a7f4a92bfd97

## Ownership and extraction evidence

Layer L1. Sole productive consumer: `01_core/src/compiler/eval/call_dispatch/instance_methods.rs`. Original behavior was in `01_core/src/compiler/eval/call_dispatch/call.rs:70-263` at HEAD `6fc546566`, clean tree, 2026-10-01 01:04:22 UTC. This is internal extraction, not fresh parity/performance measurement.

Clone evidence before decision: instance_methods.rs:17–18 evaluates target,
collection_methods.rs:17–18 reevaluates it.
`lab/results/construction/diagnostics/arrays-dicts-item6-2026-10-09.md` records
HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, working tree/hashes,40002
extra Value::clone calls for20000-item array and4002 for2000-item dict when adding
.len(). Causal attribution is inferred from code/with-without read difference;
residual clone of same magnitude after transfer refutes it.

## Current exclusive contract

Keep ordered static Value instance-method match for State/Counter/SpotColorant/
Color/Gradient/numbers/geometry/Version. Resolve receiver through shared cache
helper, borrowing for current match; if unhandled transfer evaluated receiver to
next dispatch without deep clone/reevaluation. Evaluate args only as needed.
Keep handlers/spans/args/returns/priorities/traces/public contract/phase/default/
compatibility/L1 purity; never erase value on fallthrough or clone collections
just to inspect type.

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

## Closed-domain decision and preservation

### Evidence before decision

At checkpoint `370d78355bd646d1abead5bcacef215288cc8834`,
`01_core/src/compiler/eval/call_dispatch/instance_methods.rs:10–243`
and the caller/producer evidence recorded in
`lab/results/v16-corrections-2026-10-19/batch-c/agents/structural/l0-audit.json`
show the current decision and its refusal path. That receipt records UTC,
working-tree diffstat and exact source/owner SHA-256 before this amendment.
The existing clauses above establish the behavior to preserve; an open Rust
match is structural evidence, not proof of additional language admission.

### Exclusive policy

All listed complement Value variants defer. Within handled families: Type must be
Counter and method at/display; SpotColorant must be tint; Color/Gradient/Int/Float have
their own name predicates; Angle, Dir, Align, Duration, Length and Version require their
enumerated names. Guard refusal also defers without args. State and Counter are
deliberately delegated unconditionally to their own method validator.

Move all Value pattern guards into nominal arms. Within Value::Type, explicitly
partition Counter from every other Type; Counter with a method other than at/display
also defers. Preserve SpotColorant.tint and existing Angle/Dir/Align/Duration/Length
predicates and all preexisting numeric/color/version name gates. State/Counter always
delegate to their owning validator. Test refused methods with panic arguments, accepted
representative methods, cache retention, non-Counter Type, and unknown State/Counter
methods without silently skipping their validators.

The explicit nominal complement is: `None`, `Bool`, `Str`, `Array`, `Dict`, `Module`, `Datetime`, `Func`, `Content`, `LocatedContent`, `Auto`, `Relative`, `Ratio`, `Stroke`, `Fraction`, `Location`, `Regex`, `Tiling`, `Bytes`, `Decimal`, `Selector`, `Symbol`, `Args`, `Label`, `Path`.

### Acceptance and refutation

Preservation controls run before and after the repair. A real temporary enum
variant in a disposable complete workspace must fail with E0004 at this exact
decision after repair; failures at other decisions alone are insufficient.
Exercise nested closed domains separately where present. The structural RED is
the original V16/open evolution boundary, not a fabricated runtime defect.
Any changed result, message, span, callback count, argument evaluation or refusal
route refutes preservation. Retain informational V19 groups with their rationale;
add no suppression, hidden catchall, linter/configuration weakening or new policy.

Internal continuous ADR-0127: no public field/trait/signature, product default,
phase or compatibility change. L0 precedes code; reseal only valid owner pairs
after V15/V26. Require focused and full workspace tests, build/all-targets, fmt,
strict Clippy/Rustdoc, path checks, direct/reverse lineage and differential SARIF
without new errors or warnings outside the selected repairs. Heavy checks are
serialized under one job, 12 GiB maximum, 8 GiB high and zero swap. Historical
parity claims and unresolved scope exclusions above remain bounded.


## Fallible Source and file-registration integration

Human approval on 2026-10-22 is retained in
`lab/results/panic-elimination-2026-10-22/source-contract-approval.json`;
its review SHA-256 is `2c879e8afa66721a8952dc8b9e7cf3c92dce58bf91aae5e28da5d603f5aa4d42`.
Source::{new,new_with_parser,detached,detached_with_parser} now return the existing
SourceResult<Source>; SystemWorld::register_file returns FileResult<FileId>.
Preserve this unit's successful content/id/span/order/diagnostic behavior while
propagating construction/registration failures through its existing error channel.
A tuple-returning entry returns its error in the existing result component and
retains already accumulated warnings. A synthetic source slot stores a failed
construction as FileResult rather than inventing a Source. Test-only fixture
helpers must explicitly require their valid construction/registration result;
all previous substantive assertions remain. No productive unwrap/expect, panic
catch, default Source, identity reuse or silent error is permitted for this migration.
This clause supersedes only the old infallible return/panic expectations for the
five approved APIs; it does not authorize unrelated signatures, fields, phases
or broadening/loss of existing diagnostics or negative controls.

## Diagnostic catalog migration (ADR-0133)

Batch `batch6` (ADR-0133): the tests of this unit assert the keyed messages (`Key(args)`) of the eval `bindings`, `call_dispatch` and `math` migration instead of their former English text; no production message of this unit changed. The test doubles of this owner follow the new `FileError::NotFound(path)` and keyed `World` signatures of ADR-0133; no production message of this owner changed. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

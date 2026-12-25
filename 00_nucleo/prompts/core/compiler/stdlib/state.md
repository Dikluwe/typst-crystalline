# L0 — state object and methods
Hash do Código: 9707367a

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/state/language-semantics.toml sha256:58a1e343cd346a842c0e0a2760c8b7438e89054b228d00a1b4972019320996e5

## Evidence before specification

Exclusive L1 consumer `01_core/src/compiler/stdlib/state.rs`. Historical shared-context read audit HEAD `2f42d64253547734564513a1159ee6b584c1c4b4` at 61-182,348-395 measured get/display/at/final snapshots and pre-callback value. Early State binding Func→callable Type(State) and constructor/document-registry design are historical supporting measurements, not version-string parity. Historical probes against `9f2b6e8715237cb086899a42873660fe744622e8` retain their original snapshot limits and do not certify later pins. The October reference was `bd5ebec285505889e8ff1d4f68804ab147a699f3`. Read `lab/parity/vanilla.json` for new comparisons. Language semantics, syntax, morphology and observable diagnostics govern acceptance; enum/match/algorithm structure is mechanics. Source inspection is not inferred upstream intent.

Direct display type coverage was incrementally measured: Type short name, dimensions/Ratio/Relative/Angle/Fraction repr; Array uses common repr; Dict omission caused blank measure benchmark despite already-correct numeric measurement. Shared repr returns ordered `(width: 42.85pt, height: 7.24pt)`/empty`(:)`; this is separate from table default Stroke and old measurement-accuracy debt, not a regression in numeric measure. Temporary p1339_observation display ledger hook was explicitly retired; preserved telemetry evidence cannot authorize residual instrumentation.

Current `lab/results/construction/diagnostics/lote-a1-callbacks-reflexao-seletores-2026-10-17/` before/final-freeze/state-counterproof/target-controls preserves HEAD `b1b486f3d42431f8ea360bc5712637ee1e3d4f6c`, dirty-tree/UTC/stat/source/binaries/argv and oracle `bd5ebec285505889e8ff1d4f68804ab147a699f3`. state(key) valid with None, per-reader init and demanded Func actions refute earlier fixed-arity/eager-materialized-only model. A1-S1 init-in-update proposal withdrawn. Human A1-S2 ratification in `lab/history/construction/records/00_nucleo/materialization/state-reader-runtime-2026-10-17/review.md`, SHA `6d6a176b8e27cc53c38fe6650c03c217448059f4e7287fd8848fe54e80247fa4`, covers five signatures/reading phase. Future-update-error probe further requires entire demanded-key fold before prefix selection, implemented under `00_nucleo/prompts/core/compiler/stdlib/state/resolve.md`; no copied intermediate-state vector requirement.

## Exclusive current construction, reading and observation contract

Global state is callable Value::Type(Type::State), repr state/type equality retained. native_state(key,init?) accepts string key/optional any init default Value::None, no named, arity 1–2, no extra evaluations. This supersedes old state("total") missing-init error; wrong key keeps exact `state() requer string como primeiro argumento`, wrong arity retains owner's error policy. Value::State{key,init} markup becomes existing locatable Content::State for document registry. Pure L1, no global mutable state/I/O; same-key actions are document ordered, not Location integer order. Local-show-rule state isolation beyond this global-key contract remains separate.

state_update existing public helper/signature remains Set constructor Content::StateUpdate, no reads. Crate-private state_method_update converts Func to StateUpdate::Func, others delegate Set. Legacy native_state_update/native_state_update_with/native_state_display/native_state_final/native_state_at remain compatibility routes, sharing modern/legacy action sequences without copying init into updates or early Func execution.

Modern get/at/final resolve requested key from receiver init via private resolve descendant with Engine, complete SourceResult including later same-key callback error, selected prefix/final value and no unread callbacks. state_get/state_final signatures(state:&State,ctx:&mut EvalContext,engine:&mut Engine<'_>,span:Span); state_at_location adds Location; all SourceResult<Value>. native_state_final/native_state_at use existing NativeFuncWithEngine ABI(ctx,args,world,current_file,scopes,engine). Only five approved signatures/phase change; no public fields/variants/trait change. Legacy key reads begin eligible legacy init or None, keep missing key/label/argument rules and no-action materialized fallback for Rust fixtures; registry-explicit private helper also serves display.

Get context-only retains exact `state.get() can only be used inside context`. At accepts direct Location or resolved label; argument validation precedes known-context gate. Preserve `missing argument: selector`, `unexpected argument`, `expected label, function, location, or selector, found {type}`, `text is not locatable` for String, ``label `<x>` does not exist in the document`` and `can only be used when context is known`. Modern no-update uses init, global legacy State-at/final retains None where contracted. Capture original label/dependency/absence, not permanently resolved Location eliminating dependency.

Display reads same complete value before optional callback, observes first, runs callback once and converts result to Content; this is Crystalline extension, not current upstream method parity. Callback reads join same causal registry, callback error remains body error, not successful read. Preserve Content/Str/Int/Float/Bool/Type conversion and common repr for Length/Ratio/Relative/Angle/Fraction/Array/Dict, no empty fallback for these types. Existing display contextual/deferred routes otherwise retained.

Record only actually executed reads in approved EvalContext-local observation storage from block evaluation start, independent of later Element demand. Each request retains key/init/route-fallback/original label-or-Location/span and full result/error; no mutated TagIntrospector/global state. Logging read does not select replay, creation/update/deferred display is not read. In selected block, replay delegates same Engine-enabled reading under captured context without outer display callback/contextual-body reexecution; current approved resolver Func actions are permitted only demanded reading, superseding earlier no-Engine/no-Func/replay-materialized restrictions. Compare full observations through eval owner, not opaque repr/ignored values; report incompleteness. Without Element demand retain ordinary orchestration. Do not revive retired temporary ledger hook or fabricate additional callbacks/events; future instrumentation requires measured L0/formal cfg.

## Acceptance and limits

R1–R12 functional RED before code: unread callback, distinct same-key reader init 1/10 after+1, Func/Set/Func, reused occurrence, future-key callback error, lexical capture/context restore even error; controls for legacy no-actions/None/init/label and display coercions/once/error. State before/after Element, moved/absent labels and callback nested reads preserve selected-replay behavior without new selection. Basic constructor/update/get/context/display/distinct keys remain. No incidental universal State/closure/show-scope repair, no extra approved public surface.

Valid 1:1/pins before owner-restricted reseal; build/workspace/doctests/strict Clippy/Rustdoc/fmt/strict-reverse V1/V5/V15/V26/V16 no increase, sequential 12GiB/High8GiB/swap0/jobs1. debug 0/incremental0 is validation-only, measured resources not inferred representation gain. Preserve all unrelated renderer/phase/callback boundaries.

## Diagnostic catalog migration (ADR-0133)

Batch `batch4`: the errors of `state` are keyed (`ExpectedFound`, `MissingArgument`, `UnexpectedArgument`); a read outside `context` reports `ContextRequired` with its two hints. The test doubles of this owner follow the new `FileError::NotFound(path)` and keyed `World` signatures of ADR-0133; no production message of this owner changed. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Displayed numbers (2026-12-24)

**Measurement.** Vanilla displays integers, floats and decimals with the minus
sign U+2212, drops a zero fraction of a float and shows infinity as `∞`
(`typst-library/src/foundations/repr.rs:56-144`, `value.rs:191-207`). At
`b95ffd4c85` content showed `-3`, `-2.0` and `-inf`.

**Decided behavior.** The state owner formats numbers for display, both in
context output and for markup interpolation. `repr` and `str` are unchanged.

Prepared on 2026-12-24 after the request (“Sim, os dois”): vanilla-parity correction of displayed text, without a protected contract or pipeline phase change; reviewed and approved by the user on 2026-12-24 (“Sim, aprovo”).

## State and context display of values — 2026-12-25

`value_to_content` kept its own partition, which showed several families as
Text or as nothing. It now shows a value as the markup adapter does, so context,
counter, state and numbering results match markup insertion. Int, Float and
Decimal keep their minus sign. Module shows nothing, as before.

Prepared on 2026-12-25 after the request (“Sim, nova rodada”): vanilla-parity
correction of how values are shown, without a new public signature or pipeline
phase change; reviewed and approved by
the user on 2026-12-25 (“Sim, aprovo”).

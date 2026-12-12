# L0 — compiler/eval/closures
Hash do Código: 3de2d1a1

**Layer:** L1
**Exclusive consumer:** `01_core/src/compiler/eval/closures.rs`
**Governance:** ADR-0107, ADR-0108, ADR-0127, ADR-0129, ADR-0130.

## Source evidence

The current exclusive consumer defines the following owned boundaries:

- `01_core/src/compiler/eval/closures.rs:40` — `fn apply_closure`.
- `01_core/src/compiler/eval/closures.rs:186` — `fn eval_closure_expr`.

Prior source readings supporting these clauses (snapshot provenance is
retained in the assigned history diagnostic, not asserted as a fresh measurement):

- `lab/typst-original/crates/typst-eval/src/call.rs:693-715,728-735`.
- `typst-eval/src/call.rs:638`.

## Contract

Own closure construction and application. Capture an eager immutable lexical
snapshot. Preserve parameter patterns, positional/named/default/spread handling,
definition-time evaluation of defaults, recursive self binding and the existing
maximum call depth of 80. Use isolated local scopes and a reborrowed Engine with
the causal route, styles and sink. Consume Return and reject residual Break or
Continue with their owned forbidden diagnostic.

Missing required parameters fail as missing arguments, not None; extra arguments
are errors, with leftover positional errors preceding leftover named errors.
Named-default parameters are keyword-only and do not consume positional values.
Recursive self is bound before parameters, so a same-named parameter shadows it.
Pattern parameters consume one positional value. Consume named and
positional arguments through remove_named/remove_positional(0), keeping Args
occurrences and views coherent. Preserve all residual sink occurrences, their
names, ordering, duplicates, individual spans and aggregate span. The current
sink order is residual named occurrences first, then residual positional ones,
preserving order within each group. Nonterminal-sink limitations are not silently
changed.

Keep the causal parameter/body origin in the private Func origin metadata;
known origins survive aliases, With and factories and are never replaced merely
because a later expression yields the same value. Do not execute closures to
compare identities or recover a source by searching equal values.

Under cfg(p1339_observation), record the real function/body SyntaxNode and actual
result/flow along the existing callback ledger path. Do not manufacture a Func
for a body, re-evaluate a body for instrumentation, or expose ledger behavior in
normal builds. Preserve recursion, style and context semantics in both builds.


## Local contextual rule identity

Prior evidence: green-text1.log and its receipt under
`lab/results/construction/diagnostics/context-paridade-2026-10-18`, HEAD
`b7e7c83223e5daa67bbdf124c36b5b7f93200731`, candidate1 working tree. The
local-inside-context control regressed from L to R. context_stabilization.rs:257
creates a fresh EvalContext; rules/show.rs:455–456 starts RuleId at the inherited
rule's same zero. textual.rs:86–103 composes by identity, so local delta collides
with inherited rules. before.json.gz records vanilla L at pin
`bd5ebec285505889e8ff1d4f68804ab147a699f3`. Local controls and distinct-rule
callbacks/products can refute this causal inference.

Before executing a Capturer::Context closure body, reserve every RuleId in the
causal Engine's present eval.context.recipe snapshot in private next_rule_id.
Use max(id.saturating_add(1)), as the apply owner already does for recipes.
Execute no rule, anticipate no body and install no global rule in evaluation;
change no public signature. Function closures and absent snapshots retain
existing behavior. This ADR-0127 continuous-flow correction repairs internal
identity collision inside the existing phase.

## Diagnostic catalog migration (ADR-0133)

Argument errors of closures use `MissingArgument`, `UnexpectedArgument` and `UnexpectedNamedArgument`; the invalid parameter pattern is the Crystalline-only `InvalidParameterPattern`. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Script-evaluation parity (2026-12-05)

**Measurement.** Vanilla binds closure parameters in declaration order (`lab/typst-original/crates/typst-eval/src/call.rs:690-735`): the sink takes `positional args - positional params` values at its own position, an unnamed `..` sink absorbs the rest without a binding, and the body runs in a new `Vm` whose flow starts empty (`call.rs:682`, `call.rs:741`), so a `return`/`break` pending in the caller survives the call. Crystalline (`01_core/src/compiler/eval/closures.rs:84-152`) bound the sink last (`f(..a, b)` gave `(arguments(2, 3), 1)`), ignored unnamed sinks (`unexpected argument`) and took the caller's pending flow at `closures.rs:182` (`cannot break outside of loop`, `"nope" != 6`). Sections: `scripting/params.typ:params-sink-at-start`, `params-sink-in-middle`, `params-sink-unnamed`, `params-sink-unnamed-empty`, `scripting/return.typ:return-in-first-arg`, `scripting/loop.typ:loop-break-join-in-last-arg`.

Provenance: base commit `9e1942291` (clean tree); probes compiled each upstream section with the pinned vanilla `lab/typst-original/target/release/typst` and with the crystalline release binary built from that commit (copy `cry0`), then with the binary built from the uncommitted working tree of this package; RED: every `script_evaluation_*` test expression fails on the base binary and holds on vanilla.

**Decided behavior.** A spread parameter is kept in `params` as a `ClosureParam` whose `pattern` is the `Spread` node and whose `name` is the sink name (empty when unnamed); `sink_name` keeps its meaning. `apply_closure` counts the positional parameters, consumes the sink's share at the sink's position and binds the rest after the loop (named first, then the sink's positionals); an unnamed sink binds nothing. The caller's flow is set aside before the body and restored afterwards. RED-first tests: `script_evaluation_argument_sinks`, `script_evaluation_flow_survives_calls`.

Approved on 2026-12-05 (“Continue com os erros só do cristalino”): vanilla-parity correction of script evaluation.

## Origin of a context's result (2026-12-12)

The measurement is in `00_nucleo/prompts/core/compiler/realize/mod.md` (section “Delayed contexts keep the shown occurrence”). For `#let f(n) = context f(n + 1)`, `#show list: it => context list([b])` and `#show table: it => context table([b])`, vanilla reports the show depth limit at the context's body (`f(n + 1)`, `list([b])`, `table([b])`): call results take the span of their call. Once the recursion is bounded, crystalline reported it with no position, because the content returned by a context closure had no origin (`01_core/src/compiler/eval/closures.rs:182–207` at base `db50e6562`).

**What must hold.** When a closure captured by `context` returns content with no origin of its own, that content takes the span of the closure's body through the existing `Source` carrier. Content that already has an origin, other values and every other closure are unchanged. The carrier is transparent to equality and fields.

Classification (ADR-0127): vanilla-parity correction of a diagnostic position; no public signature, default or pipeline phase changes.

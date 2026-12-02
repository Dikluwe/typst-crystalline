# L0 — compiler/eval/whole_recipe — Selectorless lexical transformations
Hash do Código: 8faabbcf

Layer: L1
Exclusive consumer: `01_core/src/compiler/eval/whole_recipe.rs`

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/eval/core.toml sha256:9a193bdaa08a4eb5b41e9d4124388d0de24bd66776fedf04ef9273c1390462ec
- 00_nucleo/prompts/_nuclei/eval/selectorless-lexical-tail.toml sha256:71ad860813663f018ea800aa8b0da87299a4b48e5b91ff70238a1cfc5769c471
- 00_nucleo/prompts/_nuclei/eval/textual-recipe-frontier.toml sha256:983b118684c0ddab1fbb3c619744957c2e1f93af7708b82c97f665e47410fbf3

## Selectorless lexical-tail completion (2026-10-29)

### Measurement before decision

`lab/results/construction/diagnostics/readiness-fixes-2026-10-28/` preserves
`selectorless-owner-audit-2026-10-29.json`, `selectorless-tail-before/`,
`selectorless-flow-before/` and `selectorless-error-before/`. Their receipts bind
HEAD212aed0449150dd296ceea13fc2be665cc5db01a, exact uncommitted diffstat,
qualified physical12 binary/source, source programs, UTC and pinned vanilla
64c5e8c02fe0394d913ead36e42ef8c1334d2107/tree483bd6f1d8ac8810db47b65336d402647955fd17.
Current eval owners are unchanged from that measurement; layout14 changes do not
explain the selectorless rejection. Native markup.rs:39–56 and code.rs:31–55
apply the transformation to the remaining lexical tail; styles.rs:497–526
displays its result. Current rules/show.rs:95–106 rejects absent selectors.
The measured styles are declaration/body10/20 and nested12/14/18pt. Hidden
selected child callbacks do not run; ordinary BODY errors precede APPLY. Open
tails still call APPLY before Return/Break, returning RESULT or retaining WRAP LOST.
Native function/arity diagnostics retain actual transformation/parameter spans.
These are language semantics, morphology, effects and diagnostics, not Rust
identity, upstream recursion or PDF-byte requirements. Each unchanged rejection,
repeated effect, lost rich body/style, incorrect flow or origin refutes closure.

### Classification and boundaries

This completes the already named selectorless/general-tail pending scope in
expression_dispatch. It is a private lexical evaluation operator through existing
function calls. No existing selected recipe moves out of deferred realization,
no eval/layout phase moves, and no public/default/compatibility contract changes.
ADR-0127 continuous parity flow applies: owning L0 first, true functional RED,
GREEN, valid shared graph, resealing and revalidation. Earlier broad language
about deferring show recipes refers to selected recipes; this bounded lexical
operator is specified here without authorizing eager selected-child application.

### Exclusive captured transformation and application

Own one private captured whole-tail value containing the existing Transformation,
declaration StyleChain, selected rules Arc, guards, file and actual transform span.
Capture delegates the shared cast to the show owner. It creates no selector,
RuleId, public carrier or selected ShowRecipe. Apply consumes the captured value
and an already evaluated Content tail exactly once. Install declaration context,
retain rich Content/Str/None/Style semantics and use existing apply_func/display
for function results. Set a real Args span for the actual transformation and
preserve available function/parameter/body origins; fill only truly detached errors,
never infer offsets from messages. Callbacks may be bound functions.

Temporarily capture selected recipes during whole callbacks so hidden children
remain unexecuted. Isolate pending caller FlowEvent around function application
because closures.rs:170–192 otherwise consumes shared ctx.flow. Restore caller
flow, deferral, styles/rules/guards/file on success and error, without modifying
closure/call-dispatch contracts. No separate source-evaluation context or replay.

Reuse the existing insertion services in their current order for newly emitted
output: special scalar Raw interception only for newly displayed values, Table
insertion capture, Sequence capture at actual origin, then textual local-output
capture. Existing Content keeps its rich body and completed recipe provenance;
never generically reapply structural/textual show to the supplied tail. Relative
lexical inheritance remains owned by those existing capture services. Keep earlier
prefix outside the returned product. Use existing display semantics; unmeasured
Module/other display debts are not certified by this feature.

Tests live here and use actual source evaluation with the existing in-memory
World contract, followed by actual layout for declared text sizes. Before any
implementation require failing markup and CodeBlock tests for identity/wrap,
nested/order, declaration/body10/20 and12/14/18, prefixes, bound function, scalar,
None, rich Strong/Heading, hidden child show versus ordinary BODY evaluation,
APPLY/return/break, actual diagnostics and80/256 sequential identities. Preserve
ordinary selected-rule positive controls and Source/mask boundaries. No mirror
of helper fields, relaxed expected values, new ignore or increased depth limit.

No public fields/methods/signatures/modes/flags, global state, I/O, dyn/PropMap,
unsafe or dependency/recipe change. Keep static exhaustive dispatch. Own only
this lexical transform; markup and CodeBlock owners fold their own boundaries.
Nuclei remain declarative and never code @prompt targets. After focused GREEN,
seal valid1:1 graph and run unchanged final stable-batch gates under12GiB/High8GiB,
zero swap and one job. No general readiness or performance closure until measured.

## Diagnostic catalog migration (ADR-0133)

Batch `batch4`: the tests of this owner read the diagnostics of `panic`, `assert` and the other migrated stdlib functions through `described`, and assert their key and arguments instead of their text. The test doubles of this owner follow the new `FileError::NotFound(path)` and keyed `World` signatures of ADR-0133; no production message of this owner changed. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

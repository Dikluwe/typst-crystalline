# L0 — compiler/eval/modules
Hash do Código: 159e4b5a

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/builtin-module-identity.toml sha256:e79fb4e7f291d69f9108a4b17738b205861d818c6e9eeea873c337dc64bad2f8
- 00_nucleo/prompts/_nuclei/builtin-root-retention.toml sha256:08e9f23ba773c1fd5ed43bf67a985c2593f0c002b0fb6084ef9f883a0ef020c7
- 00_nucleo/prompts/_nuclei/eval/core.toml sha256:9a193bdaa08a4eb5b41e9d4124388d0de24bd66776fedf04ef9273c1390462ec
- 00_nucleo/prompts/_nuclei/eval/source-validation.toml sha256:727a433beef7710d70729176c3b5a5f851b7e98be320c7594b86e5b269d8d49d



**Layer:** L1
**Exclusive consumer:** `01_core/src/compiler/eval/modules.rs`
**Governance:** ADR-0107, ADR-0108, ADR-0127, ADR-0129, ADR-0130.

## Source evidence

The current exclusive consumer defines the following owned boundaries:

- `01_core/src/compiler/eval/modules.rs:44` — `fn eval_imported_file`.
- `01_core/src/compiler/eval/modules.rs:117` — `fn eval_module_import`.
- `01_core/src/compiler/eval/modules.rs:251` — `fn eval_module_include`.

Prior source readings supporting these clauses (snapshot provenance is
retained in the assigned history diagnostic, not asserted as a fresh measurement):

- `lab/typst-original/crates/typst-eval/src/import.rs:82-103`.
- `lab/typst-original/crates/typst-eval/src/import.rs:82-105`.
- `typst-library/src/lib.rs:374`.

## Contract

Own imported-file evaluation, module import and include. Obtain sources and
package resolution only through World; preserve current FileId, Route cycle
detection, isolated Engine/scopes, exported bindings, sink and diagnostic traces.
Construct the imported global stdlib object with public name global under lexical
binding std. Ordinary imported modules retain their own stored names.

## Historical delayed imported composition — superseded by laboratory graph contract

### Evidence before decision

The received consumer at HEAD
`3c6b0ce7b7632cc74b004cea6681e4746e63d28d`, uncommitted tree,
`modules.rs:60,108-111`, builds a stdlib from one World.inputs query for each
import and initializes an isolated context. The qualified delayed candidate in
`lab/experiments/watch-startup-neutral/apply.py:45-57` changes only this
composition/seed transport; the measurements and limits are in
`00_nucleo/diagnostics/stdlib-qualification-2026-11-06.md` and
`stdlib-cli-residual-2026-11-06.md`. `entities/module.rs` retains allocation
identity; sharing the same Module graph between files would change observable
language equality and is prohibited.

### Exclusive call and context transfer

At the existing stdlib-construction point in eval_imported_file, obtain
World.inputs exactly once, in the existing source/cycle/validation/effect order.
Pass those inputs, caller features and the caller's private slot to
`stdlib_snapshot::resolve` owned by
`00_nucleo/prompts/core/compiler/eval/stdlib_snapshot.md`. Use its returned
owned Scope in the existing global/std/Library composition. Pass its returned
seed into the newly initialized local EvalContext before evaluating that file.
Preserve the original full_error/features/target and show-rule isolation.

Do not skip import evaluation, cache Module products, share caller scopes or
styles, query World.inputs a second time, change includes/object imports,
reorder validation/warnings/traces or alter any public signature/default/phase.
The first import builds the seed; matching later imports instantiate fresh
identities. Mismatches use a separate seed for their subtree without replacing
the caller's seed. Root/expression builders remain with the hub owner.
Internal integration authorized on 2026-11-06; continuous ADR-0127.

A bare Module expression uses the syntactic import binding name (identifier,
field or literal file-derived name), not Module::name(). Dynamic source without
as/items fails with `dynamic import requires an explicit name` and
``you can name the import with `as` ``. Dynamic as/items/wildcard imports remain
valid. Wildcards copy exported bindings; item aliases preserve missing-item
diagnostics at the original-name span. Include keeps string/path routes and
causal traces without changing caller bindings into imported exports.

After successful source validation, a bare identifier import with neither as
nor items emits exactly one `this import has no effect` at the source identifier,
without hints or trace. Preserve it even if a later expression fails. Field,
file, alias, items, wildcard, dynamic and failed imports do not acquire this
warning by generalization. Keep existing rename-warning limitations explicit
rather than broadening the warning contract. Existing Portuguese diagnostic
literals in the consumer are observables, not prose to translate.


## HTML feature gates and module identity

### Evidence before decision

HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, uncommitted tree.
`lab/results/construction/diagnostics/html-feature-identity-2026-10-17/before.json.gz`
retains UTC/status/exact diffstat/full sources-L0/hashes; all2123 prior hashes
checked before matrix reuse. before-probe.json.gz keeps argv/fixtures/output/
binary SHA. Historical vanilla pin `9f2b6e8715237cb086899a42873660fe744622e8`,
binary `7fa91e57df43593beef70967898d776d69c8f593b1f324ccb552290821c171ea`.
fields.rs:39–52 gates format.html, not std.html; identity.rs:84–101 identifies
modules by names/bindings. Valid-import probes refute parity: std.html direct/
alias/closure/reexport accepts disabled Html; global.typ with type/format/document/
ordinary asset is wrongly gated; format.typ with svg/png/pdf/html functions gets
wrong html/bundle gates. Initial let m = import probe invalid (import returns none),
archived candidate-probe-syntax, no evidence credit. Pinned module.rs:138–154 reads
binding guard, code.rs:347–368 anchors field. Language semantics/diagnostics,
not required BindingGuard/upstream addresses. Parent L0 field_access.md:61–62
already forbids std identification by binding comparison.

### Exclusive imported-stdlib identity

Construct isolated imported-file stdlib via Module::stdlib(stdlib.clone()).
File-exported modules remain Module::new with file name and no std/format
authority. Keep World resolution/warnings/content/import-include semantics.

Consume pinned builtin-module-identity nucleus. Marker is private mechanics
implementing existing gates, no new public contract; continuous ADR-0127.
Module stays opaque, no exported fields/methods; compare public declarations/
signatures before/after. No public/phase/default authorization.

### Acceptance and limits

Real RED before code; GREEN gates/homonyms/aliases/closures/imports in eight
profiles, preserving message/hint/span/causal precedence. Disabled-feature
rejection and active-feature acceptance classified separately; no MATCH/Preserved
credit from active-feature cases for disabled cases. Keep prior cross-file std
module equality divergence; no Module Eq/global-parity claim. Revalidate prior
std.html-disabled matrix/active controls. No publication/commit/release. Require
build/full suite/strict all-targets Clippy-Rustdoc/fmt/V1/V5/V15/V26/reverse/global
differential without new error-warning. Reseal only six owners after valid
ownership/nuclei; heavy tasks sequential MemoryMax 12 GiB/High 10 GiB/swap0/jobs1.

## Feature-gate causal continuation

candidate-1/validation-green.log records four passing controls and real argument
test failure: std.html(panic(...)) panics before gate. before-set-probe.json.gz
retains UTC/hashes/sources/bilateral outputs at same HEAD/uncommitted tree:
called std.html/format.html/std.asset/format.bundle evaluate args before gate;
set std.html/std.format.html/alias hides target error/ignores args. Missing
set variable/field wrongly accepted; false condition short-circuits. Active-HTML
set alias ignores panic only in Tekt. Language order/diagnostic/effect.
collection_methods.rs:36 evaluates args before module authentication;
set.rs:44 uses ok() resolving target, :326 authenticates HTML by literal syntax.

Preserve prior identity responsibility. fields owner extracts three gates into
eval-internal check_module_field_feature(&Value, &str, Span, Features) ->
SourceResult<()> and calls it before lookup; other owners duplicate no diagnostics/
rules.

L0 precedes correction; internal/parity continuous ADR-0127, pinned
builtin-module-identity unchanged, no public field/fallback/suppression change.
Keep controls/eight-profile matrix; add bilateral effect/set checks with/without
feature. Full suite reruns after new source freeze; changed source cannot reuse
old gates.


## Invalid imported sources and inherited context

### Evidence before decision

HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, uncommitted tree.
`lab/results/construction/diagnostics/import-syntax-2026-10-17/before.json.gz`
retains UTC/status/exact diffstat/sources/L0/hashes;2125 prior hashes checked.
before-probe.json.gz keeps bilateral fixtures/argv/output/binaries;
before-context-probe measures eight profiles/real Bundle. Historical vanilla pin
`9f2b6e8715237cb086899a42873660fe744622e8`, binary SHA
`7fa91e57df43593beef70967898d776d69c8f593b1f324ccb552290821c171ea`.
modules.rs:108 enters eval_markup without root validation; include repeats at324.
mod.rs:649/778 validates main entries with distinct warning handling. Reserved/
mixed/nested panic101 at ast/mod.rs:94 while pin gives syntax error at real
source. Missing strings/expressions may be accepted, prefix panic precedes syntax
error, module warnings lost. Upstream lib.rs:71–82/128–137 validates
errors_and_warnings before eval; import.rs:36–47 records file trace. Infer no
intent from mechanics: acceptance is no crash/improper effect and causal
spans/hints/traces.

modules.rs:104–106 inherits only full_error: enabled Html/A11yExtras/Bundle
fails imports as disabled; module document in Bundle target fails as Paged.
before-context-probe's bundle exports child.html in pin, fails Tekt: propagation
error, not new target. Prior format:format.html attempt archived in
context-format-function-attempt has separate argument-contract divergence, not
target evidence; valid fixture uses .html/auto inference.

### Exclusive validation and context propagation

For local/package import, after Source/cycle resolution validate root through
helper before bare_name/stdlib composition/eval_imported_file; send warnings to
engine.sink.warn_diagnostic. Execute no invalid-file prefix or publish bindings.
eval_imported_file is private already-validated-source boundary. Valid file's
local_ctx inherits caller full_error/features/target, keeping apply_show_rules
false, local scopes/styles/show-rules/guards/current budgets. Add
Tracepoint::Import(path) at import.span to file validation/eval errors in include's
causal order; not object imports/bare-identifier warnings/local item-selection
errors. String/path include validates root after source/cycle and before child
Engine/effect; keep Include map_err, also on validation failures. Private static
validate+eval block may share map_err without API change. Preserve World/package/
cycle/lexical binding/other Portuguese diagnostic literals. Co-located current-
API tests cover errors/hints/origins/traces/no effects/warnings/package-path/
nested include/profiles/Bundle target.

Internal continuous ADR-0127, L0 before code. No public Rust/default/flag/
SourceDiagnostic-Tracepoint/World/Sink/eval-layout change. Private static helper/
closure; pinned source-validation nucleus shares policy across owners.

### Acceptance and open boundaries

Functional RED before implementation, no productive catch; tests may use
catch_unwind only to convert old crash to readable failure. GREEN requires errors
before effects, nonfatal warnings/stable dedup, imported-source provenance/nested
traces. In-memory World package, RootedPath include, all feature profiles and
Bundle document are mandatory controls. Keep main/expression/valid-file controls/
frozen corpus; no active-feature credit for expected disabled-profile rejection.
Probes retain complete stderr/HTML, no byte normalization to declare parity.
Existing markup/diagnostic differences are not silently equivalent. Parser/
include morphology/document.format/imports of unsupported categories remain
separate work unless corrected/measured in this scope.

Valid ownership/V26 before restricted reseal. Build/workspace/all-targets Clippy
-D warnings/-D unfulfilled_lint_expectations/strict Rustdoc/fmt/V1/V5/V15/V26/
reverse/differential SARIF without new errors/warnings. Extraction may move
uniform three-error-type V19 to new owner, keeping exhaustive match/justification.
Heavy tasks sequential, 12 GiB/High 10 GiB/swap0/jobs1. No commit/push/merge/release/
lint suppression.

## Closed-domain decision and preservation

### Evidence before decision

At checkpoint `370d78355bd646d1abead5bcacef215288cc8834`,
`01_core/src/compiler/eval/modules.rs:283–366`
and the caller/producer evidence recorded in
`lab/results/v16-corrections-2026-10-19/batch-c/agents/structural/l0-audit.json`
show the current decision and its refusal path. That receipt records UTC,
working-tree diffstat and exact source/owner SHA-256 before this amendment.
The existing clauses above establish the behavior to preserve; an open Rust
match is structural evidence, not proof of additional language admission.

### Exclusive policy

Only Str and Path are accepted by the following include dispatch. The listed complement
receives <invalid path> temporarily, then errors with include: caminho deve ser path ou
string, recebeu {} at path_span before trace_path is used. It never authorizes a file
read or include under that synthetic path.

The synthetic trace path is never passed to World: all non-Str/non-Path values
immediately fail in the following source dispatch before source lookup or Include trace
creation. Keep the existing Portuguese diagnostic, actual expression span and error
precedence. Test rejected None/Bool/Int/Content with a World whose include operations
panic, plus string and rooted-path inclusion and traces using the existing in-memory
World.

The explicit nominal complement is: `None`, `Bool`, `Int`, `Float`, `Array`, `Dict`, `Module`, `Datetime`, `Func`, `Content`, `LocatedContent`, `Auto`, `Length`, `Relative`, `Ratio`, `Angle`, `Color`, `Stroke`, `Fraction`, `Align`, `Location`, `Gradient`, `Regex`, `Tiling`, `Bytes`, `Decimal`, `Duration`, `Version`, `Selector`, `Symbol`, `Args`, `State`, `Counter`, `Label`, `Dir`, `Type`, `SpotColorant`.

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

## Measurement before decision — laboratory builtin graph, 2026-11-13

Base is frozen builtin-root, HEAD48e5a2570159c6fc325babe883bac7d1c1fbd4b2,
uncommitted laboratory composition. freeze-builtin-root.json records exact
UTC/source/binary hashes. Its census still observes1411 Scope::define calls
per plain/layout warm compilation despite zero registry builder calls.
stdlib_snapshot.rs:42,80-248 recreates Modules/functions; eval/mod.rs:877-917
and modules.rs:60-87 repeat global composition. This is construction mechanics.

builtin-identity-audit/receipt.json records pinned vanilla64c5e8c0 queries at
2026-11-13T07:16:50Z and negative controls at07:19:05Z, source/fixture hashes,
argv, HEAD and checkout diffstat. Language comparisons root/import sym,std,
calc,raw.line return true upstream and false in line-products. Local aliases
stay equal and a user module named calc remains unequal in both. Upstream
typst-library/src/lib.rs:231-247 constructs one Library graph, and typst-eval/
src/lib.rs:42,67,105,151 gives each file that library. This corroborates observed
language behavior, not an assertion of upstream intent from behavior alone.
Sharing the immutable builtin graph is an inference supported by these probes;
stale inputs/features, authority leakage, changed diagnostics or failed negative
homonym/registry tests refute it. Separately created raw.line.with() equality
is a known independent debt and is outside this experiment.

User authorizes experiments without another permission, laboratory only.
The current contract below supersedes the old per-file builtin instantiation
requirement, including the prior deliberate cross-file std equality debt.
No changes to Module/Func/Value equality or user-module evaluation are authorized.

## Current exclusive laboratory graph contract

At the original input-query boundary, call resolve with current inputs and features. Use the returned seed global view directly for Library instead of recomposing std/colors/text. Transfer that same seed to the fresh child EvalContext. Keep source resolution/validation/cycle/error ordering, full_error/target/features/show isolation, actual user-file evaluation and final ordinary Module::new. Imports cannot see root registry overlays. A mismatch returns an isolated subtree without replacing the parent seed.

## Productive adoption scope — 2026-11-18

The user explicitly authorizes the cumulative packages with measured gain. This
owner adopts only its finalized implementation in the preserved capture candidate
29115606, qualified together with its required dependency owners; earlier
laboratory-only exclusions are superseded only for this specific implementation.
Existing current project ADR scope clarifications and conservative fallbacks
remain in force. No additional public method, default or phase is invented here;
already specified optional capabilities keep their explicit authority/None paths.
Diagnostic census, no-retain ablations and blocking watch markers are not product
features. Current adoption uses disk-backed task targets, one Cargo job,12GiB AS,
8GiB tree RSS and no swap; prior task-specific temporary-target paths are scoped
to their original correction. Require real capture RED→GREEN, complete suites,
lineage/ownership, source/effect/invalidation controls and measured before/after
and pinned vanilla comparison. No commit is authorized by this adoption.

## Import sources, item paths and file diagnostics — 2026-11-30

Evidence: `00_nucleo/diagnostics/import-sources-package-2026-11-30.pt-BR.md`
(HEAD `5252a1518`, pinned vanilla `crates/typst-eval/src/import.rs:23-168`).
This section supersedes the earlier string-literal/module-only source rule, the
Portuguese cycle and include literals, and the rename-warning limitation above.

- **Source.** Evaluate the import source as an expression (a string literal is
  its string value) and decide by the value. `str` and `path` load a package or
  file (cycle check, syntax validation, isolated evaluation and import trace as
  before); `module`, native `function` and `type` are used directly. A user
  closure, or a `with` of one, fails with `cannot import from user-defined
  functions`. Any other value fails with `expected path, module, function, or
  type, found <vanilla type name>` at the source span.
- **Module names.** A loaded file module is named by its path stem and a
  package by its spec name; the name no longer gates `as`/items imports.
- **Bare imports.** Without `as` and items, a literal string, identifier or
  field source binds its lexical name. A dynamic string or path source fails
  with `dynamic import requires an explicit name` and the existing hint; an
  invalid literal file name fails with `module name would not be a valid
  identifier` and hint ``you can rename the import with `as` ``.
- **Rename.** `as` binds the source value (module, function or type) before
  items are handled, so `as` with items binds both. `x as x` on an identifier
  source and `item as item` warn `unnecessary import rename to same name` at
  the new name.
- **Scopes.** Wildcards and items read the value scope from the field-access
  owner (`value_scope`): module bindings, the native function namespace, or the
  type scope table.
- **Item paths.** Each item path is walked component by component. A missing
  component pushes `unresolved import` at that component and stops that item; a
  non-final component without a scope pushes `cannot import from user-defined
  functions` for a closure or `expected module, function, or type, found
  <vanilla type name>` otherwise. All item errors are returned together after
  the remaining items are bound. A feature-gated module field fails with
  `cannot import `<field>` because the `<feature>` feature is not enabled` and
  the same two hints as field access.
- **File diagnostics.** A cycle fails with `cyclic import` at the source span,
  for imports and includes. `include` of a value that is not `str` or `path`
  fails with `expected path or module, found <vanilla type name>`.
  `include` of a module value stays unsupported in this owner: imported files
  are evaluated without show rules and drop their content, so including that
  content would differ from including the file. It fails with `cannot include
  a module value` and hint `include the module's file path instead`.

Approved on 2026-11-30 (“Aprovo A–C”):
`00_nucleo/diagnostics/import-sources-package-2026-11-30.pt-BR.md`.

## Diagnostic catalog migration (ADR-0133)

Batch `batch3` (ADR-0133): the diagnostics reported through this unit are keyed messages, so its tests assert the key and arguments through `described` (or the rendered text where a legacy path still reports text) instead of reading `.message`. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

Batch `batch4`: the tests of this owner read the diagnostics of `panic`, `assert` and the other migrated stdlib functions through `described`, and assert their key and arguments instead of their text. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

Batch `batch6` (ADR-0133): the tests of this unit assert the keyed messages (`Key(args)`) of the eval `bindings`, `call_dispatch` and `math` migration instead of their former English text; no production message of this unit changed. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

Imports and includes report `CyclicImport`, `CannotImportFromUserFunctions`, `ExpectedFound`, `UnresolvedImport`, `DynamicImportNeedsName`, `InvalidModuleName`, `ImportFeatureNotEnabled`, `UnnecessaryImportRename`, `ImportHasNoEffect` and the Crystalline-only `CannotIncludeModule`; world errors are carried as `External`.

The tests assert the keys of the syntax errors (for example `ExpectedThing(expression)`, `DuplicateArgument(x)`, `InvalidBaseNumber(hexadecimal, 0xZZ)`) in place of the former text or `External(...)` wrappers. The errors of the `World` path and package methods arrive as keyed `Message`s and become the diagnostic's message unchanged (`message_diags`), instead of `External` text. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

Batch `finalE` (2026-12-02), External audit: An invalid package specification in an import reports the keyed message of `PackageSpecError` (`PackageSpecMissingAt`, `PackageSpecInvalidNamespace`, and the other `PackageSpec*` and `PackageVersion*` keys) instead of its text. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Miscellaneous evaluation parity (2026-12-07)

The import-syntax test `import_syntax_rejects_malformed_alias_items_and_wildcards_without_panic` uses the empty
hexadecimal literal `0x` instead of `0xzz` as its second lexer error beside the invalid Unicode escape: invalid
digits are evaluation errors since `00_nucleo/prompts/core/compiler/lexer/code.md` §"Miscellaneous evaluation
parity (2026-12-07)" (vanilla `crates/typst-syntax/src/lexer.rs:1044-1055`), while an empty base literal remains
a syntax error. The test still proves that a module with several syntax errors reports all of them with the
import trace and no panic.

Provenance: base commit `4d59d1f26` (clean tree) plus the uncommitted working tree of this package (2026-12-07,
files listed by `git diff HEAD --stat`).

Approved on 2026-12-07 (“Sim, continuar”): vanilla-parity correction without a pipeline phase change.

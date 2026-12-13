# L0 — Compiled query helper
Hash do Código: 9d6cb441


**Layer:** L3
**Exclusive consumer:** `03_infra/src/query_helpers.rs`

Pinned Tekt dependencies (canonical linter metadata):

```text
```

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/introspection/content-snapshot.toml sha256:d9b2ab50748dec1246d8a55c0b702fa2ee5e23dd737bedf3689e6c9f0297ac29


## Current evidence

- `03_infra/src/query_helpers.rs:21` — `CompiledQueryError`.
- `03_infra/src/query_helpers.rs:32` — `query_compiled_elements`.

These are current local source anchors, not a new upstream parity measurement.

## Contract

Own the compiled query helper `query_compiled_elements` and its error type `CompiledQueryError`: it compiles the document once, evaluates the selector as a code expression and transports the located query values. Do not implement JSON/YAML/repr formatting, field realization, CLI --field/--one selection or a new L1 selector model. Presentation belongs to `00_nucleo/prompts/shell/cli.md`; command composition belongs to `00_nucleo/prompts/wiring/query.md`.

Located values use the causal realization index of the final compiled introspector: source and generated occurrences, selected location order and cardinality for every locatable kind and label. Equal fields never collapse distinct elements. For an entry with captured fields (`Some`), clone the complete IntrospectedContent and transport its exact Location as LocatedContent. Preserve the captured label; never rebuild a captured-field entry from a selector/registry, discard its snapshot or replace Some by None. No output serialization or default-field fabrication belongs to L3.

## Verification boundary

Existing tests cover document-versus-selector-versus-retrieval failures, metadata/figure/heading/footnote results, match ordering and label transport. Located values preserve public fields/labels through the L2 serializer. This prompt records the current consumer; it does not resolve archived approval/provenance gaps or certify fresh upstream parity.

## Approved compiled-query API

### Evidence and approvals



`lab/results/construction/diagnostics/plano-debitos-2026-10-06/before.json.gz`
measured error → document warnings → deprecation and the specific replacement hint
against the historical pin. Upstream query.rs:43,51–64 and compile.rs:779 order
these explicitly. Human `confirmo` on 2026-10-06 approved replacing ADR-0045 §8's
prior warnings→errors order through its amendment; candidates/hashes are retained
in `lab/history/construction/records/00_nucleo/materialization/warnings-cli-aprovacao-2026-10-06.json`.

`query-residuos-2026-10-06/before.json.gz` retains HEAD/tree/UTC, pin/binary hashes,
sources/commands/stdout/stderr/status. Missing-file controls (relative, ./relative,
absolute) show the pinned oracle exits 1, empty stdout and one line:
`error: input file not found (searched at INPUT)`. Tekt exited 2 using MainNotFound
Display. `infra/world.rs:150–155` already distinguishes typed MainNotFound from Io.

The same diagnostic's query-stdin-callback succeeded where vanilla reported error
and trace; query-context-success lost generated metadata; nested-error disappeared;
query-selector-quotes failed at the old selector limitation before a document
error; where-level was rejected rather than returning [2]. Document-error-invalid-
selector establishes compilation precedence; valid-document-invalid/text-selector
establishes retrieval failure without deprecation. Contextual eval reference and
where controls already match through the current paged compilation. Upstream
query.rs:34–66 compiles before retrieval; :86–105 evaluates selector in default
Scope then converts to LocatableSelector. Locally query_helpers.rs:488–522 consulted
only Module, while pipeline.rs:182–214 already compiled with the final introspector.

Human `confirmo` on 2026-10-06 approved the new compiled-query API/path, receipt
`query-compilada-aprovacao-2026-10-06.json`. Historical candidates/manifests remain
receipts; this owning contract is current. These measurements do not certify the
new upstream pin or require copying upstream execution mechanics.

### Exclusive helper contract

```rust
pub enum CompiledQueryError {
    Compilation(Vec<SourceDiagnostic>),
    Retrieval(String),
}
pub fn query_compiled_elements(
    world: &dyn World,
    source: &Source,
    selector: &str,
) -> (Result<Vec<Value>, CompiledQueryError>, Vec<SourceDiagnostic>);
```

First compile through compile_query_context; failure retains raw Compilation
diagnostics. On success evaluate selector with existing code evaluator in separate
stdlib scope, empty expression introspector/default Features/transient code Source.
Never interpolate selector into query(...) or run document again. Expression Source
stays internal; its errors are retrieval text, never formatted against document
Source. Eval error is Retrieval("failed to evaluate selector: "+messages joined
in order by ", "). Expression warnings unpublished as upstream retrieve; compilation
warnings stay separate.

Reuse public native_query with Args of one evaluated value and final-introspector
EvalContext. Str/Regex yield Retrieval("text is not locatable") before legacy
string-name conversion, never reinterpret text as kind. L1 owns composition/
locatability, no L3 .where parser/function-name matching/new Selector model. Preserve
original locatable-conversion message in Retrieval. Return Array Vec<Value> with
LocatedContent/exact captured fields, no fabricated fields/cardinality-chosen index.
The CLI uses this compiled helper.

## Label transport without captured snapshot

green-cli-refined.log in query-compilada-2026-10-06 finds <fig-one> figure missing
JSON label. native_query
returns store element, registry retains Location/label. Do not modify L1 store/
frozen fields. For LocatedContent fields=None, query final introspector's
query_labelled by exact Location, carry found label through Content::label_auto
in new IntrospectedContent(None), preserving already-Label body. Some retains
all original fields/label exactly, never replace with None/rebuild from registry.
Order/cardinality unchanged; CLI label RED→GREEN, internal parity/no new phase/API.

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

## Diagnostic catalog package (ADR-0133)

L3 does not join diagnostics into text. A failed selector returns `CompiledQueryError::Selector` and a failed result read returns `CompiledQueryError::Evaluation`, both carrying the diagnostics, so L4 renders their text through the L2 catalog.

Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Diagnostic catalog migration (ADR-0133)

Batch `batch6` (ADR-0133): the tests of this unit assert the keyed messages (`Key(args)`) of the eval `bindings`, `call_dispatch` and `math` migration instead of their former English text; no production message of this unit changed. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Diagnostic catalog migration (ADR-0133)

Batch `finalC`: `CompiledQueryError::Retrieval` carries a keyed `Message` (`QueryTextNotLocatable`, `QueryResultNotArray`). Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

Batch `finalE` (2026-12-02), External audit: the selector error travels as a keyed message, never as formatted text. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Removal of unused production code (L3 package A)

Measurement at HEAD `11c78c210` (clean tree): no production code in L1–L4, including `04_wiring/src` and the `lab/benches` workspace member, called `parse_selector`, `summarize_query`, `count_element_in_content` (with its list/enum group walkers, `has_any_text` and `count_variant`), `query_to_summary` or `query_elements`; only this unit's own tests and the non-compiling `lab/parity` harness referenced them. `04_wiring/src/query.rs` composes `query_compiled_elements` only.

Removed, with their types `ParsedSelector`, `QuerySummary`, `SelectorKind` and `QueryError` and their private helpers (`is_document_element_kind`, `value_plain_text`): the selector parser, the approximate summary projection (document-group counts, metadata plain-text summary), `query_to_summary` and the legacy located-result entry `query_elements`. The specification text of the approximate walkers, the legacy causal-realization-index clause, the prepared-table index clause, the approximate-summary decisions, the list-container count, the Symbol and issue 8954 reader clauses and the `InvalidSelector*` message notes described only that deleted code and was removed with it; their approvals remain recoverable from version history. The Nuclei `source-origin`, `symbol-identity` and `cell-realization` pins were dropped because this unit no longer traverses `Content`; each still has other consumers. The `content-snapshot` pin stays: located values transport the exact captured snapshot.

Tests: seven tests were re-pointed to `query_compiled_elements` with their count/content assertions (heading count, metadata values, empty result, invalid selector now `CompiledQueryError::Selector`, footnote count, metadata/figure order, label transport). Twenty-seven tests were deleted because their behavior existed only in the deleted code: fifteen `parse_selector` tests (including the `math.equation` alias and the element-kind names), six approximate-count tests (`list`, `enum`, `par`, `link`, `raw`, `quote`: the production path returns an empty list for these non-locatable kinds, a finding recorded here and not asserted), the two `has_any_text`/`count_variant` space and math controls and the four `batch_g` approximate-group tests.

Approved on 2026-12-03 (“Aprovo A”).

## Figure, counter and introspection parity (2026-12-07)

Measurement and the full section list are recorded in `00_nucleo/prompts/core/compiler/eval/rules/apply.md` (same section). A queried Figure now carries a field snapshot that includes its `label` (`core/compiler/introspect/walk.md`, same section), so `query_compiled_elements` no longer wraps it in a label (it wraps only snapshot-less content, `03_infra/src/query_helpers.rs:83–98`, unchanged). The CLI output for `#figure[one] <fig-one>` queried by `<fig-one>` is identical for the base binary, the new binary and the pinned vanilla (`label` is `"<fig-one>"`). What must hold: the label-wrapper test `p1285_query_elements_transporta_label_sem_criar_match_extra` uses a metadata element (no snapshot), and `query_elements_carry_a_figure_label_in_its_snapshot_fields` checks that a figure keeps its label in its snapshot fields with exactly one match.

Provenance: base commit `c68510984` (clean tree), release product binary SHA-256 `a64b315aed05de23a6cd7cace4eac80b66822103df4c69849fb222efb5595c74`; after: uncommitted working tree of this package (files listed by `git diff HEAD --stat`), release binary built from this sealed tree (its SHA-256 is recorded in the package report); pinned vanilla `a6dcd82927b2a44bb089bc9151e29566e84e7d5a`, SHA-256 `e36333ee02be2066646ad632996d92468af9a60b834c6e518ce00ccf3221bb3b`. Every section of `lab/typst-original/tests/suite/**/*.typ` ran with the standard preamble from a scratch directory under `lab/typst-original/tests`, removed afterwards.

Approved on 2026-12-07 (“Sim, continuar”): vanilla-parity correction of figure fields, counters and introspection without a further pipeline phase change.

## Locatable selectors of locate and query (2026-12-12)

**What must hold.** The compiled query evaluates `query` with a known context, because `query` now requires one as in vanilla (`core/compiler/stdlib/foundations/query.md`, same date, with the measurement). The command-line query keeps its behavior.

Approved on 2026-12-12 (“Continue com o próximo pacote de tekt-accepts”): vanilla-parity correction of the locatable selectors of locate and query; reviewed and approved by the user on 2026-12-12 (“Sim, aprovo”).

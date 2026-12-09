# L0 — Shell CLI eval/query serialization
Hash do Código: ead0c874

**Layer:** L2
**Exclusive consumer:** `02_shell/src/cli/serialize.rs`

## Ownership and boundary

This owner holds `CliError`, `serialize_eval`, `serialize_query`, `serialize_query_with_format`, `serialize_semantic`, the borrowed `SemanticJson` view, the YAML writer and the cfg(test) `semantic_to_json` oracle. Its regressions live in the cfg(test) child `cli/semantic_json_tests.rs`, owned by `00_nucleo/prompts/shell/cli/semantic_json_tests.md` and declared from `serialize.rs`. This prompt was split out of `00_nucleo/prompts/shell/cli.md` by the atomization below; the root owner keeps the command tree, parsing, intent dispatch and the clauses that span units. Clauses moved here keep their wording and their evidence.

## Eval/query serialization

Public serialization entrypoints remain `serialize_eval`, `serialize_query` and `serialize_query_with_format`, returning Result<Vec<u8>, String> without I/O. The legacy query wrapper delegates to JSON. Share semantic projection rather than formatting Rust Debug.

Raw accepts only Value::Str and Value::Bytes, returning their exact bytes without newline. Other values yield this exact body, with a newline between its lines:

```text
cannot print {public_type} in raw format
hint: `--format=raw` only supports strings and bytes
```

JSON is compact or pretty according to the selected flag and ends with newline. YAML recursively emits valid structured values with two-space indentation and a final newline; pretty does not change YAML values/output. String quoting must preserve values and distinguish scalar-like strings from booleans/null/numbers.

Query projects the same public values. With --one, require exactly one element before looking up --field; otherwise `expected exactly one element, found {N}`. A missing field for that single result is `no such field found for element`. Without --one, a field request filters out elements lacking the field and emits the remaining values as an array; without field, emit an array of projected elements. Apply JSON/YAML serialization after cardinality/field selection.

## Borrowed JSON emission from the immutable projection

At received HEAD `0a15ccebf861e3cc0ea16d0397d55dc057664556` with the
working-tree changes identified by `performance-integration-decisions-2026-11-10.md`,
`02_shell/src/cli.rs:1085-1163` projects and selects semantic values before
`:2051-2096` constructs a second recursive serde_json::Value tree. The C28 lab
comparison in `c28-direct-json-lab/medidas.md` measured less temporary heap and
CPU in the public emission calls for compiled query and evaluated values.
Those measurements do not describe complete CLI latency. These are internal
storage mechanics; JSON/YAML presentation and diagnostics are observables.

Serialize JSON through a private borrowed `SemanticJson<'a>(&'a SemanticValue)`
implementing serde::Serialize, directly into the final Vec via the existing
serde_json::to_vec/to_vec_pretty backend, followed by exactly one LF. Do not
construct another recursive JSON tree, clone strings/keys/subtrees, add caches,
unsafe, dependencies, product flags, public APIs or a new pipeline phase.
The private view must not retain borrowed data after serialization.

Preserve first occurrence order and last value for equal object keys, including
nonadjacent and nested duplicates. Arbitrary private Object projections need
not have unique keys. A shallow, object-local index of borrowed keys/values is
permitted; count its allocation cost. Use expected-linear or loglinear work,
never pairwise rescanning of wide objects. Preserve i64 through serialize_i64,
finite f64/-0.0 with the same serde_json backend, and all nonfinite floats as
JSON null. Strings, Unicode, escapes, empty arrays/objects and compact/pretty
must keep their existing presentation. Propagate every child/serializer error;
the public error prefix remains `failed to serialize result: `.

Do not change SemanticValue, projection, snapshot authority, query field
selection/cardinality/drop behavior, YAML, Raw, deprecation or callers. The old
semantic_to_json converter may remain only under cfg(test) as a regression
oracle, never in the productive JSON path. Keep independent regression goldens
and serializer failure tests in the private cfg(test) child
`cli/semantic_json_tests.rs`, owned by
`00_nucleo/prompts/shell/cli/semantic_json_tests.md`.

This is an internal, reversible implementation change under ADR-0127 continuous
flow: signatures, defaults, phases and compatibility remain unchanged. Refute
acceptance on changed semantic values/presentation/errors, escaped references,
or cost merely shifted outside the measured public call. Any measured timing
claim must distinguish emission from the complete product and report dispersion.

## Atomization (ADR-0109)

Owner of `02_shell/src/cli/serialize.rs`, split from `00_nucleo/prompts/shell/cli.md` with no behavior change; `CliError` and the three serialization entrypoints stay reachable at `typst_shell::cli::`.

Approved on 2026-12-03 (“vamos atomizar o cli”; “Sim, confirmo”): ADR-0109 atomization of the L2 CLI.

## Gradient repr and tiling text fill parity (2026-12-08)

Measurement: at base `e91b0cc2b` (clean tree) the eval serialization test `p1285_eval_version_e_fallbacks_preservam_repr_publica` (`02_shell/src/cli/serialize.rs:615-625`) expected a 180-degree linear gradient to serialize as `gradient.linear((oklab(...), 0%), ...)`, which was the base crystalline repr without the direction argument. Vanilla `crates/typst-library/src/visualize/gradient.rs:1096-1140` prints non-default linear directions before the stops; the gradient repr owner `00_nucleo/prompts/core/compiler/eval/repr/paint.md` now follows it and names 180 degrees `dir: rtl` (vanilla's `dir: ttb` label for 180 degrees at `gradient.rs:1103-1104` contradicts its own constructor and is not copied).

What must hold: eval serialization keeps embedding the public repr unchanged; the expected JSON string of that gradient is `gradient.linear(dir: rtl, (oklab(65.95%, 0.2, 0.108), 0%), (oklab(56.22%, -0.05, -0.17), 100%))`. No serializer behavior changes and no L0 sentence is replaced.

Approved on 2026-12-08 (“Sim, continuar”): vanilla-parity correction without a pipeline phase change.

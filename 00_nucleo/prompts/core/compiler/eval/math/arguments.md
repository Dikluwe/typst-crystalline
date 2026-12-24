# L0 — compiler/eval/math/arguments
Hash do Código: 19319dcd

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/math/call-arguments.toml sha256:2216358a7e23079093ab52e66fddb835d899aa955b0c16d01c336c94e478c2bc

## Ownership and evidence

Layer L1. Exclusive productive consumer: `01_core/src/compiler/eval/math/arguments.rs`. At HEAD `e754ab364a221dbe344852178e84bd42b02c463e` with a clean tree, `01_core/src/compiler/eval/math.rs:10-16,251-575` contains the extracted behavior. SHA-256, time and initial state are recorded in `lab/results/construction/diagnostics/atomizacao-eval-math-2026-09-30-before.json.gz`.

## Contract

Parse named arguments, ordinary arguments and matrix rows while preserving AST order and spans. Preserve signatures, language semantics and diagnostics from `00_nucleo/prompts/core/compiler/eval/math.md`; preserve pipeline phase, defaults and compatibility. Extraction remains internal to L1, without I/O or mutable global state.

## Acceptance

The L1 suite and math tests must pass; `crystalline-lint .` must validate ownership and hashes. Do not infer performance gains.

## Mathematical namespace and explicit Code arguments

### Evidence before decision

`lab/results/construction/diagnostics/math-residuos-table-cell-2026-10-06/before.json.gz`
shows bare-none/bare-align-left/bare-center resolving through Code/global where
the pinned vanilla produces unknown variable with math hints. code-none and
code-align-left are positive controls. Historical upstream
`lab/typst-original/crates/typst-library/src/foundations/scope.rs:81–100` searches
lexical scopes and base.math, using global only for diagnostics. Local
compiler/eval/math/arguments.rs:40–75 reparsed none as a literal; :115–130
redirected MathIdent to globals. code-auto also shows a Code Auto literal
converted to Content.

Syntax/semantics correction: a singleton MathIdent wrapper remains math, never
a reparsed Code literal. Only Code Ident uses the globals route; MathIdent keeps
lexical/math resolution and hints. Explicit Auto, like None/Bool, uses eval_expr
in both authorized arms. Preserve prior Code expressions, locals, content and
callbacks. The inference that those two routes cause the negative controls is
refuted if they still diverge after correction. No public or phase change.
Require RED→GREEN for bare-none/left and bilateral bare/#/local controls.

### Typed lexical values: refutation and current contract

local-refuters-before.json.gz in that diagnostic directory measures local-left/
local-none accepted by vanilla but rejected as content by Tekt; local-auto/
local-boolean report auto/boolean cast errors in vanilla and content in Tekt.
The collection uses the first repair binary
`a62789ae46d2dbc3ab9ecd0137a94f3ed18c6d44a2b54869b9b77f600d36cdd5`,
with complete sources/UTC/state. This refutes that preserving the locals'
display route preserves argument type. Upstream foundations/scope.rs:81–100
returns the real lexical Value.

MathIdent resolving a local binding returns its cloned Value without display
coercion before the cast. A singleton MathIdent wrapper delegates to the same
argument route, preserving the math/Code boundary and missing-name hints.
Local Content remains Content; None/Auto/Align/Bool retain type. Do not alter
general mathematical text resolution or globals. Require RED→GREEN for typed
locals and bilateral controls for the four refuters, preserving measured #,
bare and local Content controls. Historical evidence remains qualified by its
recorded pin and code state.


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


## Typed mathematical inputs — measured 2026-10-29

### Measurement before decision

lab/results/construction/diagnostics/readiness-fixes-2026-10-28/
math-input-findings-before-decision.json binds actual build3/source, pinned
oracle64c5e8c0, UTC, HEAD/dirty stat, exact sources and binary hashes. The fifteen
math-input-values-before cases isolate Ratio, Code local/loop/Func and escaped
accent failures with Length/Relative/literal/Math local/Content and Bool controls.
math-escape-callback-values-before uses a CONTENT-returning callback: an escaped
argument has type content versus native symbol; String stays str. Its markup
escape function is text versus symbol, while literal A stays text. The earlier
raw-Type-return callback has an independent return-display failure and does not
authorize changing callback return policy. All affected owners remain identical
to the archived actual build3.

### Exclusive correction and acceptance

In eval_math_arg_value, a singleton synthetic Math wrapper whose real sole child
is Code Ident or Escape delegates to the same typed argument route, in addition
to the existing singleton MathIdent. Code Ident and Escape use the existing
code evaluator exactly once, retaining actual Value and original span until the
constructor cast. MathIdent keeps lexical/math lookup and missing-name hints.
Do not reparse ordinary math bodies as new Code expressions; multi-expression
and alignment-point bodies retain their existing Content paths. Remove only
the superseded display diversion for Code Ident. Preserve quoted/numeric and
all other existing argument/row/spread behavior, ordering and effects.

Co-located tests cover Ratio and Func bindings, each loop iteration, typed
math-local/literal controls, existing Content rejection, escaped accent and a
content-returning callback observing raw Symbol. Strings remain strings and
prose accent arguments remain rejected. No callback-return-policy expansion.

Internal measured parity correction follows ADR-0127 continuous flow: L0 before
actual functional RED, implementation only after RED, GREEN and source-bound
full tests/build/fmt/Clippy/Rustdoc/lint/lineage. Preserve all earlier positive
visual/history and JPEG criteria; no normalization, suppression or limit change.

## Math calls package

Math call arguments follow the language's `MathArgs`. The argument list is read as a flat sequence of arguments and semicolons, through the parser's row wrappers; a code array (one that opens with a parenthesis) stays one argument. A positional argument adds its value; a named argument and a spread of a dictionary are kept apart from the rows; a spread of an array or of arguments adds its positional values, and its named ones apart. Each semicolon gathers the positional values since the previous semicolon into one array; after the last semicolon, any remaining positional values form one more array. The named values come first in the resulting arguments.

A semicolon directly after an embedded code expression ends that expression and does not end a row. A call or field access whose root is a code identifier, which only `#` introduces in math, is evaluated as code and keeps its value.

Expose `lr_wrapper` and `call_lr_wrapper`: a symbol whose value is a single left delimiter of the language's left/right pairs, with `⌈` and `⌊`, is callable. Its one positional body, displayed, is wrapped in the pair; a named `size` takes a relative length and makes the wrapper `lr` with that size; another named argument fails with `unexpected argument: NAME`, a missing body with `missing argument: body`.

Expose `unparse_math_args` for a callee that is not a function: the arguments and their punctuation, in source order, as content inside `lr`: each comma and semicolon as its symbol, inside the parentheses, spaces dropped as a parenthesized math group drops them, and each positional argument displayed as in `$#x$`, with displayed text as math text. A named argument fails with `named-argument syntax can only be used with functions` and a spread argument with `spread-argument syntax can only be used with functions`, each with the hints `` `NAME` is not a function `` at the callee and the escape the language suggests; all such errors are reported together.

Approved on 2026-12-01 (“Aprovo A–D”): `00_nucleo/diagnostics/math-calls-package-2026-12-01.pt-BR.md`.

## Diagnostic catalog migration (ADR-0133)

Batch `batch3` (ADR-0133): the diagnostics reported through this unit are keyed messages, so its tests assert the key and arguments through `described` (or the rendered text where a legacy path still reports text) instead of reading `.message`. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

Batch `batch6` (ADR-0133): the diagnostics of this unit (math arguments, delimiters, `scripts`/`limits`/`sqrt`/`root`/`floor`/`ceil`/`norm`/`bar` arity, unknown math variables and their hints, symbol deprecation warnings) are keyed messages, with the vanilla English text measured on the pinned binary; the deprecation text of a symbol is carried as `External`. The test doubles of this owner follow the new `FileError::NotFound(path)` and keyed `World` signatures of ADR-0133; no production message of this owner changed. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.


## Value-cast parity (2026-12-04)

**Measurement.** Base `01_core/src/compiler/eval/math/arguments.rs:52-76` reparsed a math argument as code and evaluated it whenever the first code expression was a literal, even if the reparse had errors: `]1` became the integer `1`. Vanilla evaluates math arguments as math. Probe: `$ lr(]1) $` — vanilla ok, crystalline `expected content, found integer` (suite `math/delimited.typ:math-lr-call`).

Provenance: base commit `9191afc6d`; probes compiled with the pinned vanilla `lab/typst-original/target/release/typst` and the baseline crystalline binary `/dev/shm/pkgA/typst-base`, as listed in `/dev/shm/pkgA/sections.tsv` (upstream suite sections that only crystalline rejects).

**Decided behavior.** The code reparse is used only when it parses without errors; otherwise the argument stays math content.

Approved on 2026-12-04 (“Erros só do cristalino”): vanilla-parity correction of value casts.

## Math argument morphology parity (2026-12-07)

Measurement (base commit `1633ff9adf3d9c53a31275138094fcb938c6bd10`, clean tree, release binary SHA-256 `431fb775fc8933efe18cd2d4bfae08e7dae77076f413f24ee5b6c56a2cf9b3a3`; pinned vanilla `a6dcd82927b2a44bb089bc9151e29566e84e7d5a`, SHA-256 `e36333ee02be2066646ad632996d92468af9a60b834c6e518ce00ccf3221bb3b`): vanilla evaluates each math argument as math, spaces included (`lab/typst-original/crates/typst-eval/src/call.rs:460–543`; spaces of a math body are kept by `lab/typst-original/crates/typst-syntax/src/ast.rs:943–945`), and the arguments of a non-function callee keep their spaces too (`lab/typst-original/crates/typst-eval/src/call.rs:551–560`): `$f(a b)$` is `sequence([f], lr(body: sequence([(], [a], [ ], [b], [)])))`. At base Tekt dropped both (`01_core/src/compiler/eval/math/arguments.rs:308–310` and the math space path of `00_nucleo/prompts/core/compiler/eval/math/expression.md`), giving `sequence([a], [:], [b])` for `$args(a\: b)$` (`math/call.typ`, `math-call-escape`, `math-call-named-basic`, `math-call-2d-basic`, `math-call-2d-semicolon-embedded-code`).

What must hold: an argument keeps the spaces inside it (`$args(a : b)$` passes `sequence([a], [ ], [:], [ ], [b])`, `$args("a" #"b";)$` passes `sequence([a], [ ], [b])`), spaces around arguments and separators are not part of any argument (`$args( a; b; )$` passes `([a],), ([b],)`), and `unparse_math_args` keeps each space between its pieces as a space element. This replaces the sentence of the `unparse_math_args` contract “spaces dropped as a parenthesized math group drops them” with: spaces kept as space elements, as a parenthesized math group keeps them. A parenthesized matrix row (`mat((1, 2), (3,))`, a Tekt-only form) still reads only its non-space expressions, unchanged.

The delimiter-pair table of `lr_wrapper` now lives with the stdlib left/right owner (`00_nucleo/prompts/core/compiler/stdlib/structural/math/lr.md`), which also casts these symbols to functions; `lr_wrapper` reads the same pairs from there, with unchanged behavior.

Approved on 2026-12-07 (“Sim, continuar”): vanilla-parity correction of math morphology without a pipeline phase change.

## Line breaks in cells are ignored (2026-12-23)

Measurement, source and classification: see “Line breaks in cells are ignored (2026-12-23)” in `00_nucleo/prompts/core/compiler/math/layout/matrix.md`.

What must hold: a matrix cell whose content has a line break at its top level warns “linebreaks are ignored in cells”, with the hint to use commas, at the span of the cell. This unit provides that warning to the case and vector constructors too.

Limit: the warning comes from evaluating a math call written by name. A call from code, such as `#math.vec([a \ b])`, draws the same way and does not warn; vanilla warns there as well.

Approved on 2026-12-23 (“Sim, com aviso”): matrix, vector and case cells ignore line breaks and warn as vanilla does; reviewed and approved by the user on 2026-12-23 (“Sim, aprovo”).

## Spread and literal arrays in `mat` (2026-12-24)

Measurement (base commit `56d6672f8c`, clean tree; pinned vanilla SHA-256 prefix `e36333ee02be2066`; 2026-12-24), sections `math-mat-spread`, `-1d` and `-2d` of the upstream suite: inside a row ended by `;` the base drops every `..` argument (`mat(..nums;)` renders empty, `mat(..#range(1, 5); 1, ..#range(2, 5))` renders two cells), and an array written in code (`mat(#(..))`) is taken as rows.

Source: `lab/typst-original/crates/typst-library/src/math/matrix.rs:195-219` (every positional array is a row); the pinned binary for the grouping by `;`.

Classification: language (which cells the matrix has).

What must hold: inside a `;` row a spread contributes its items to that row, and its named items stay named arguments. Only the array that `;` builds, which has no parentheses, is row syntax; an array written in code is an ordinary value.

Approved on 2026-12-24 (“Sim, pacote do spread”): spread arguments in matrices follow vanilla; reviewed and approved by the user on 2026-12-24 (“Sim, aprovo”).

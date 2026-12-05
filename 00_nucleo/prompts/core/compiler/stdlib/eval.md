# L0 — stdlib/eval
Hash do Código: e5a03850

Layer: L1
Exclusive consumer: `01_core/src/compiler/stdlib/eval.rs`

## Evidence and classification

`01_core/src/compiler/stdlib/eval.rs:54` (pub fn native_eval); `01_core/src/compiler/stdlib/eval.rs:189` (fn eval_synthetic_root) identifies the current owner and its local entrypoints. This is implementation inspection, not a new bilateral parity measurement or an inference of upstream intent. The historical decision evidence and its original snapshot qualifications are retained in `lab/results/construction/diagnostics/sanitization-parser-stdlib-history.md`.

## Contract and ownership

Own native_eval re-evaluation using the existing NativeWithEngine ABI. Require one String source. mode defaults to code and accepts only code/markup/math; scope is a Dictionary. Preserve `missing argument: source`, `expected string, found TYPE`, `unexpected argument`, `unexpected argument: NAME`, `expected dictionary, found TYPE`, and `expected "markup", "math", or "code"` with the current long-type suffix for invalid types.

Delegate parsing to `00_nucleo/prompts/core/compiler/parse/mod.md` using parse_anchored and the supplied source anchor. Preserve real syntax messages/hints and semantic diagnostics; never replace them with a generic parse failure. A detached anchor remains detached. Argument-origin transport belongs to the call dispatcher; missing/spread/named/extra anchor limitations must remain explicit rather than fabricated from text.

Create fresh Scopes from the caller's base stdlib only; caller lexical variables are invisible. Add scope dictionary bindings in a confined scope and evaluate with a local Engine so let/set/show do not leak. Math results are inline Equation content, not a new render phase. Code returns its evaluated Value and markup returns Content.

Preserve the fresh-scope contract even when archived probes used caller-visible variables. file is not a supported argument. No filesystem, layout/render, new Value kind or additional public ABI is introduced.

## Acceptance

Preserve the specified language semantics, syntax, morphology, diagnostics, spans, defaults and public identities. Do not change signatures, compatibility, feature defaults or phase ownership through this documentary revision. Shared pinned claims remain authoritative; this prompt owns only its exclusive consumer. Architectural decisions follow ADR-0107, ADR-0108, ADR-0109, ADR-0127, ADR-0129 and ADR-0130.

## Diagnostic catalog migration (ADR-0133)

Batch `batch4`: the errors of `eval` are keyed (`Expected`/`ExpectedFound` with the quoted modes, `MissingArgument`, `UnexpectedArgument`, `UnexpectedNamedArgument`); the parser's own message and hints of an evaluated string are carried as `External`. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

Syntax errors of the evaluated string keep their keyed message and hints, so they render with the language text instead of the key name. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Script-evaluation parity (2026-12-05)

**Measurement.** Vanilla `eval` always evaluates against the library (`lab/typst-original/crates/typst-eval/src/lib.rs:105`) and turns the syntax warnings of the string into warnings (`#eval("**", mode: "markup")` warns `no text within stars`, `foundations/eval.typ:issue-6067-eval-warnings`). Crystalline built its scope from `scopes.base` (`01_core/src/compiler/stdlib/eval.rs:131`), which is `None` inside a closure, so `eval` in a show rule saw no `text` (`foundations/eval.typ:eval-in-show-rule`), and it turned every syntax error, warnings included, into errors (`eval.rs:106-119`).

Provenance: base commit `9e1942291` (clean tree); probes compiled each upstream section with the pinned vanilla `lab/typst-original/target/release/typst` and with the crystalline release binary built from that commit (copy `cry0`), then with the binary built from the uncommitted working tree of this package; RED: every `script_evaluation_*` test expression fails on the base binary and holds on vanilla.

**Decided behavior.** When `scopes.base` is absent the base is the builtin library for `engine.world.inputs()` (`crate::compiler::eval::builtin_library`), resolved even when the context has no graph yet, as in a show-rule closure. Syntax diagnostics go through `validate_syntax`: markup warnings reach the sink, errors fail. RED-first tests: `script_evaluation_eval_in_closure_sees_library`, `script_evaluation_eval_reports_markup_warnings`, and `script_evaluation_eval_without_resolved_library_sees_stdlib` in `01_core/src/compiler/stdlib/tests/eval.rs`.

Approved on 2026-12-05 (“Continue com os erros só do cristalino”): vanilla-parity correction of script evaluation.

## Set and show placement parity (2026-12-05)

**Measurement.** Vanilla rejects a `set` or `show` rule evaluated as an ordinary expression with "{set|show} is only allowed directly in code and content blocks" at the rule span (`lab/typst-original/crates/typst-eval/src/code.rs:78-83`); only the statement loops of code blocks (`code.rs:25-64`) and markup evaluate rules directly. Measured with vanilla: `#(set text(red))`, `#{ (set text(red)) }`, `#{ let x = set text(blue) }`, `#let f() = set text(red)` then `#f()`, `#context set text(red)`, `#(1 + show heading: none)` and `#((show: body => 2) * body)` are errors; `#show heading: set text(red)`, rules inside `if`/`for` blocks, `[#set text(red); a]`, and `eval("set text(red)")` in code and markup mode compile. Crystalline accepted every forbidden case (upstream `styling/show.typ:show-selector-in-expression`, `show-bare-in-expression`, `styling/set.typ:set-in-expr`).

Provenance: base commit `9e1942291` plus the uncommitted script-evaluation package; probes with the pinned vanilla `lab/typst-original/target/release/typst` and the crystalline release binary built from that working tree (`/dev/shm/typst-h` accepted every forbidden case before this change).

**Decided behavior.** Code-mode `eval` sets `ctx.rule_statement` before each top-level expression of the parsed string, matching vanilla, where the evaluated string is a code block.

Approved on 2026-12-05 (“Continue com os erros só do cristalino”): vanilla-parity correction of script evaluation.

# L0 — compiler/eval/math/expression
Hash do Código: 0ff1b68b

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/content/symbol-identity.toml sha256:5060f0989415e92d54eab2a82afd84ba11472aef635d15830f9fb6ee3469aea9


## Ownership and evidence

Layer L1. Exclusive productive consumer: `01_core/src/compiler/eval/math/expression.rs`. At HEAD `e754ab364a221dbe344852178e84bd42b02c463e` with a clean tree, `01_core/src/compiler/eval/math.rs:599-1554` contains the extracted behavior. SHA-256, time and initial state are recorded in `lab/results/construction/diagnostics/atomizacao-eval-math-2026-09-30-before.json.gz`.

## Contract

Evaluate the exhaustive mathematical expression match while preserving morphology and evaluation order. Delegate `Expr::FuncCall` to `00_nucleo/prompts/core/compiler/eval/math/expression_call.md` without moving the arm. Preserve signatures, language semantics and diagnostics from `00_nucleo/prompts/core/compiler/eval/math.md`; preserve pipeline phase, defaults and compatibility. Extraction remains internal to L1, without I/O or mutable global state.

## Acceptance

The L1 suite and math tests must pass; `crystalline-lint .` must validate ownership and hashes. Do not infer performance gains.


## Approved batch E integration

Measurement: pre-E inputs and bilateral reflection in
`lab/results/symbol-identity-2026-10-23/{baseline.json,before/receipt.json,additional/receipt.json}`.
The owner approved the native Symbol declaration on 2026-10-23.
Produce native Symbol for symbol lookup, Greek names, field access, single graphemes and shorthand. Numeric/quoted MathText remains its own carrier. Retain deprecation and scope shadowing behavior.
Preserve the existing unit responsibility and all other variants/effects; no public contract beyond the approved Content addition or phase move.

## Diagnostic catalog migration (ADR-0133)

Batch `batch6` (ADR-0133): the diagnostics of this unit (math arguments, delimiters, `scripts`/`limits`/`sqrt`/`root`/`floor`/`ceil`/`norm`/`bar` arity, unknown math variables and their hints, symbol deprecation warnings) are keyed messages, with the vanilla English text measured on the pinned binary; the deprecation text of a symbol is carried as `External`. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

Batch `finalE` (2026-12-02), External audit: The deprecation warning of a symbol is the message returned by `sym_deprecation` (see `stdlib/sym.md`). Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Math argument morphology parity (2026-12-07)

Measurement (base commit `1633ff9adf3d9c53a31275138094fcb938c6bd10`, clean tree, release binary SHA-256 `431fb775fc8933efe18cd2d4bfae08e7dae77076f413f24ee5b6c56a2cf9b3a3`; pinned vanilla `a6dcd82927b2a44bb089bc9151e29566e84e7d5a`, SHA-256 `e36333ee02be2066646ad632996d92468af9a60b834c6e518ce00ccf3221bb3b`): vanilla keeps the spaces of a math body (`lab/typst-original/crates/typst-syntax/src/ast.rs:943–945`) and evaluates each to a space element (`lab/typst-original/crates/typst-eval/src/markup.rs:98–105`), so `repr($a : b$.body)` is `sequence([a], [ ], [:], [ ], [b])` and `$args(a\: b)$` passes `sequence([a], [:], [ ], [b])`. At base Tekt sent a math space to the generic code evaluator, which returns `none` for it (`01_core/src/compiler/eval/expression_dispatch.rs:857–869`), so the same bodies were `sequence([a], [:], [b])`. The suite observes this in `math/call.typ` (`math-call-escape`, `math-call-named-basic`, `math-call-2d-basic`, `math-call-2d-semicolon-embedded-code`). The difference is morphology (language), not mechanics.

What must hold: a math space evaluates to the space content element, in every math body and every math argument. Spaces around the arguments of a call are not part of an argument, as the parser leaves them outside. Layout treats these spaces as vanilla's math layout does: they add no geometry of their own (`00_nucleo/prompts/core/compiler/math/layout/sequence_composition.md`).

Measured consequence (same provenance, uncommitted working tree of this package): the PDF bookmark of `= Title $a b + c$ end` was `Title ab+c end` at base and is now `Title a b + c end`, as in the pinned vanilla; the page raster is unchanged.

Approved on 2026-12-07 (“Sim, continuar”): vanilla-parity correction of math morphology without a pipeline phase change.

## Bracket shorthand delimiters (2026-12-22)

Measurement (base commit `da2a3bc7e1298969db00cca15bc7b2d481e9c81c`, clean tree, release binary SHA-256 prefix `19ddd32bf010ba1e`; pinned vanilla SHA-256 prefix `e36333ee02be2066`; 2026-12-22 11:11 UTC−3), `repr($…$.body)`:

| source | vanilla | base |
|---|---|---|
| `[\|x\|]` | `lr(body: sequence([⟦], [x], [⟧]))` | `lr(body: sequence([[], [x], [\|]))` |
| `[\|x)` | `lr(body: sequence([⟦], [x], [)]))` | `lr(body: sequence([[], [x], [)]))` |
| `[\|x \ y\|]` | `lr(body: sequence([⟦], …, [⟧]))` | `sequence([[\|], …, [\|]])` |
| `\|]x[\|` and `lr(\|]a/b\|])` | `⟧ … ⟦` | same as vanilla |

`$[|x|]$` is 19.378 pt wide in vanilla and 16.474 pt at base; `$⟦x⟧$` is 19.378 pt in both.

Source: the vanilla lexer turns `[|` and `|]` into a math shorthand nested in the opening or closing delimiter (`lab/typst-original/crates/typst-syntax/src/lexer.rs:713-731`), so the delimiter evaluates to the shorthand's symbol, ⟦ or ⟧. At base the delimited arm takes the delimiter's source text and keeps only its first character (`01_core/src/compiler/eval/math/expression.rs:117-120`), or the whole source text on the multiline path. A shorthand that is not a delimiter already evaluates to its symbol.

Classification: language (semantics and morphology of the content), vanilla-parity correction; no protected contract, default or pipeline phase changes (ADR-0107, ADR-0127 continuous flow).

What must hold: when the opening or closing delimiter of a delimited math group is a shorthand, the group uses the shorthand's symbol as that delimiter, on the single-line path and on the multiline path. Other delimiters keep their source text.

Limits: the multiline path keeps the existing decision to emit the delimiters as plain glyphs, one per line, rather than vanilla's `lr` over the whole body; only the delimiter symbols change here.

After (uncommitted working tree on `da2a3bc7e1`, files `00_nucleo/prompts/core/compiler/eval/math/expression.md` and `01_core/src/compiler/eval/math/expression.rs`; release binary SHA-256 prefix `6759b107235918187ee96415a3aeadd346eb83b4`, base rebuilt from a clean export of `da2a3bc7e1` with SHA-256 prefix `79d2f8ddd853a03ad6de77752b1030ef65ae33b8`; full upstream suite, 2026-12-22 11:38–11:41 UTC−3): `repr` of the three measured sources equals vanilla's, and `$[|x|]$` is 19.378 pt wide as in vanilla. No test changes class for the worse. `math-root-large-body` goes from visual (190 px) to near (6 px); `math-frac-precedence` (633 → 405 px) and `math-frac-implicit-func` (136 → 90 px) shrink. `math-shorthands` goes from 423 to 424 px: its ⟦1⟧ now matches vanilla, and what remains is the alignment of `cases`, which this package does not touch.

Approved on 2026-12-22 (“Continue”): vanilla-parity correction of bracket shorthand delimiters in math, without a pipeline phase change; reviewed and approved by the user on 2026-12-22 (“Sim, aprovo”).

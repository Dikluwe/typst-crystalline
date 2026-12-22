# L0 — compiler/stdlib/structural/math/lr
Hash do Código: 2c01224c

**Layer:** L1
**Exclusive consumer:** `01_core/src/compiler/stdlib/structural/math/lr.rs`
**Governance:** ADR-0107, ADR-0108, ADR-0109, ADR-0127, ADR-0129, ADR-0130.

## Measurement before decision

The uncommitted working tree captured in `lab/results/construction/diagnostics/atomizacao-stdlib-math-restante-2026-09-30-before.json.gz` places this behavior in `01_core/src/compiler/stdlib/structural/math.rs`. The full core baseline passed 6,401 tests with 2 ignored before movement. This is a structural regression baseline, not a new bilateral vanilla measurement or benchmark. Historical language measurements and pin qualifications remain in the parent L0.

## Language contract

Own `math.lr(..body, size: 100%)` and its bare bridge. Accept zero or more positional values via the shared content cast, interleave canonical comma text, preserve MathSequence morphology, and retain explicit `size` presence even at 100%. Shared size validation is owned by casts. Keep diagnostics, order and static native identity.

The parent `math.rs` retains only static registration and shared catalog orchestration. Existing `compiler::stdlib` bridges retain their names and visibility via direct reexports. No public signature, default, pipeline phase or compatibility change is authorized.

## Acceptance

Existing core regressions remain green. The full core suite, `cargo build` and `crystalline-lint .` pass; header ownership is 1:1. No speedup is claimed without separate measurement.

## Type and Symbol function-cast classification

### Evidence before decision

type-kind-probe.json and more-cast-probe.json under
`lab/results/construction/diagnostics/tekt-v16-figure-casts-2026-10-17` record a
candidate passing 5/6 tests but failing kind:int. Historical pin
`9f2b6e8715237cb086899a42873660fe744622e8`, foundations/value.rs:647–658 accepts
Type.constructor or Symbol.func as Func; content/element.rs:210–214 requires
to_element; symbol.rs:133–137, math/accent.rs:189–214 and math/lr.rs:144–198
classify symbolic conversion. CLI exercises 37 types; Location without a
constructor was checked in pinned source. type-kind-classes.json preserves all
38 classifications. A Symbol body/caption becomes SymbolElem upstream, while
local Content lacks that variant and current markup retains Text. That carrier/
morphology requires public evolution SY1; preserving text does not close it.

### Exclusive responsibility

Add only pub(crate) is_callable_lr_symbol(&str)->bool. A one-codepoint string in the complete pinned DELIMS start set, plus ceil/floor, is callable; empty/multiple-codepoint/unlisted-closing strings are not. lr-symbol-starts.json is the measurement. This classifies casts, creates no symbolic calls and changes neither math.lr, size, body nor its algorithm.

### Acceptance and limits

L0 first; functional Type/Symbol/textual-value RED before code, GREEN and full
batch revalidation under 12 GiB/zero swap/jobs1. ADR-0127 continuous flow adds no
public Rust contract, phase or product default. Reseal only affected owners after
V15/V26; preserve math tests and original classifiers.

## Math argument morphology parity (2026-12-07)

Measurement (base commit `1633ff9adf3d9c53a31275138094fcb938c6bd10`, clean tree, release binary SHA-256 `431fb775fc8933efe18cd2d4bfae08e7dae77076f413f24ee5b6c56a2cf9b3a3`; pinned vanilla `a6dcd82927b2a44bb089bc9151e29566e84e7d5a`, SHA-256 `e36333ee02be2066646ad632996d92468af9a60b834c6e518ce00ccf3221bb3b`): in vanilla a symbol casts to a function where a function is expected (`lab/typst-original/crates/typst-library/src/foundations/value.rs:653–658`): an accent symbol to its accent function, a left delimiter of the left/right pairs to its wrapper (`lab/typst-original/crates/typst-library/src/foundations/symbol.rs:133–138`, `lab/typst-original/crates/typst-library/src/math/lr.rs:144–157`). The wrapper takes a named relative-length `size` and one content `body` and wraps it in the pair; its repr is `(..) => ..` (`lr.rs:200–226`), except `⌈` and `⌊`, which cast to `ceil` and `floor`. Other symbols fail with `symbol + is not callable`. `repr(outline(indent: sym.chevron.l.curly).indent)` is `(..) => ..` (`math/delimited.typ`, `math-lr-sym-func-repr`); at base Tekt had no such cast and rejected the symbol.

What must hold: this owner holds the language's left/right pair table (moved here from `00_nucleo/prompts/core/compiler/eval/math/arguments.md`, which reads it through `lr_symbol_pair`) and classifies callable symbols from it. `symbol_lr_func` casts a left delimiter symbol to a function: `ceil` and `floor` for `⌈` and `⌊`, otherwise an anonymous wrapper whose repr is `(..) => ..`. Called, it takes one positional body and an optional named `size`; without `size` it builds the delimited group of the pair, with `size` an `lr` of the pair around the body, as the math call of the symbol does; a missing body fails with `missing argument: body` and an extra positional argument with `unexpected argument`.

Approved on 2026-12-07 (“Sim, continuar”): vanilla-parity correction of math morphology without a pipeline phase change.

## Flat body for several arguments (2026-12-22)

Measurement (base commit `61baa3e93752dca5094f3a9de91e690e16d83f42`; release binary SHA-256 prefix `b74f9065523d9b8e`, built from the same math code; pinned vanilla SHA-256 prefix `e36333ee02be2066`; 2026-12-22 13:07 UTC−3), `repr` of `$lr(| ]1,2\[ + 1/2|)$.body`: vanilla gives `lr(body: sequence([|], [ ], []], [1], [,], [2], [[], [ ], [+], [ ], frac(…), [|]))`; base gives `lr(body: sequence(sequence([|], [ ], []], [1]), [,], sequence([2], [[], …, [|])))`. The equation is 45.66 × 27.54 pt in vanilla and 44.45 × 22.32 pt at base, whose outer bars are not stretched.

Source: vanilla joins several arguments with content addition (`lab/typst-original/crates/typst-library/src/math/lr.rs:31-35`), which splices the children of a sequence into the result (`lab/typst-original/crates/typst-library/src/foundations/content/mod.rs:642-662`).

Classification: language (morphology of the `lr` body), vanilla-parity correction; no protected contract, default or pipeline phase changes (ADR-0107, ADR-0127 continuous flow).

What must hold: with two or more positional arguments, the body is one sequence of the arguments separated by `,`, where an argument that is a sequence contributes its children. A single argument is kept as it is.

Approved on 2026-12-22 (“Continue”): vanilla-parity correction of mid and lr sizing, without a pipeline phase change; reviewed and approved by the user on 2026-12-22 (“Sim, aprovo”).

# Prompt L0 — `compiler/stdlib/structural/par` — `par` e `parbreak`
Hash do Código: c23ad649

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/layout/paragraph-hanging-indent.toml sha256:12bf17ff10c443c56512c508693160e37e80f6ee925c506912718231b39ced12
- 00_nucleo/prompts/_nuclei/paragraph-hanging-validation.toml sha256:00e900edd4f7f3d6cd9aef545f6631615d612b377b17e9dd37f0254c4fd7cf51

- 00_nucleo/prompts/_nuclei/paragraph-break-policy.toml sha256:41e38095ab33ab1710ba11f43d6a5ca50def5a703f77a0001a066b72964c4165
- 00_nucleo/prompts/_nuclei/paragraph-composition.toml sha256:ace259e7d5754e74aba13c5ee64698b7d296f51b8905fc17dbe8b62ee1f01564
- 00_nucleo/prompts/_nuclei/paragraph-selection.toml sha256:7cea0505e4f98de6425e650b3617635e6d6baa3646b1cf8572d930c9b282b4dd

**Layer:** L1
**Exclusive consumer:** `01_core/src/compiler/stdlib/structural/par.rs`

## Evidence before specification

Native Par/Parbreak share upstream model/par.rs. Actual body co-change c98ffc8ac inserts only Par after unchanged Quote; old flow cluster was false attribution, not evidence to group Quote/Footnote. Quiet body history plus separating source responsibility determines current owner. Parent catalog `00_nucleo/prompts/core/compiler/stdlib/structural/mod.md` and common `00_nucleo/prompts/core/compiler/stdlib/mod.md` are boundary references. Historical probes against `9f2b6e8715237cb086899a42873660fe744622e8` retain their original snapshot limits and do not certify later pins. The October reference was `bd5ebec285505889e8ff1d4f68804ab147a699f3`. Read `lab/parity/vanilla.json` for new comparisons. Language semantics, syntax, morphology and observable diagnostics govern acceptance; enum/match/algorithm structure is mechanics. Source inspection is not inferred upstream intent.

Historical Parbreak probes 2026-08-24T13:20:36-03:00/dirty HEAD 45b547073d7686cdd5d3e3030c82de3e22ec395f againsta51e02804 and par.rs:697-728 measure function/repr parbreak()/zero-arg errors; no fields or parameter algorithm. Hyphenation policy/composition/selector diagnostics 2026-09-28 preserve 52/34input snapshots and distinction between ignored options, typed Styles and actual Par boundary. Initial type_mismatch long-name discrepancy is measured, local helper refines that cast only.

par.line root protocol in `lab/history/construction/records/00_nucleo/materialization/typst-passo-1414.md` explicitly confirms human gate after causal `c50abf1ab16d1de29242036ab0cb08e66170b37b`, before L1. Functional numbering proposal in typst-passo-1415.md records measured callbacks/none/page reset/arity and a later public/phase gate; no explicit post-gate receipt was located in this review. Its full specified behavior remains below with approval-provenance gap, not ratified by implementation or old root approval.

`lab/results/construction/diagnostics/tekt-v16-paragraph-2026-10-17/` extended-before/supplement-before-measurement/spacing-types-before fixes dirty HEAD06848cdcb5450f2c555626bf116bc7acd82bd82b/UTC/stat/global hashes/source/L0 and oracle 9f2b6e871. Empty Par spacing 30/em/zero/negative reveals accepted-ignored spacing, pinned model/par 212-225 requires Length/default1.2em. Hanging-validation argument-before includes aliases/missing body and invalid length must fail before missing body. Later actual hanging corpus precedes transport/application, rather than claiming type rejection proves render.

`lab/results/construction/diagnostics/bibliography-hanging-2026-10-18/before-sources.json.gz` preserves HEAD `b1b486f3d42431f8ea360bc5712637ee1e3d4f6c`, uncommitted tree, status/diffstat/UTC and 2,099 sources/L0s. before.json.gz contains 92 pairs; extra-before.json.gz 26; boundary-before.json.gz 10; repeat-before.json.gz 4. Oracle commit: `bd5ebec285505889e8ff1d4f68804ab147a699f3`; binary SHA-256: `9b2373155e9c05bbb0daf5755bf4be88a11e64bd6b4f8b376648fa27303373b9`; initial Tekt: `2cc69a555e9738dc659c06ed6d933853ab981cbb73e93c388a5b43c55afad095`. At width 160pt/margin 8/font12, hanging10 leaves first-line x8 and moves continuations x8→18; negative-5 requires x3. RTL leaves first right edge 152 and moves continuations to 142. Tekt ignores the length. MLA defaults to 18pt (1.5em); ambient set 3em does not replace it, while show-set3em requires 36pt; IEEE/Plain do not acquire hanging indent through that show-set. bibliography.where(style:"mla") does not match in the vanilla probe: preserve selector choice rather than forcing override.

Inline-only Block/Box bodies ignore hanging10; explicit Par inside them and Block with Parbreak apply it. Simple Heading/Raw/List/Quote do not. Partial, zero, repeated and empty-scope declarations close boundaries: FIRST/MIDDLE/LAST at 5.168/27.464/49.76 versus all 5.168 in Tekt. The first lexical probe used literal brackets; it was refuted, corrected to #[...] and retained as extra-before-initial, not evidence of Styled scope. Extreme values produce extractor-clipped paint; missing pdftotext output does not mean Content deletion. A partial 24pt font does not change the shared length's 12pt em, as partial-font records.

Pinned source: `typst-realize/src/lib.rs:1061–1085,1190–1219` distinguishes fragment/Par and interruption; `typst-layout/src/flow/collect.rs:72–134` selects flow; `inline/mod.rs:174,216–221` and `collect.rs:141–147` resolve shape; `inline/line.rs:496–503` positions; `rules.rs:510–523` provides CSL inset/compensation. `typst-library/src/model/bibliography.rs:112–127,367` determines default/precedence. This measures language/geometry, requiring neither vanilla Rust structure nor inferred historical intent. Lost boundaries, run-relative em, double indent, page reset, imposed greedy fallback, lost copies, reexecuted callbacks or control regressions refute closure.

## Exclusive current construction contract

native_par requires one positional Content|Str body, Str→Text; return Content::par(body) or Styled(options,Par(body)), never transparent body. Required body uses exact measured upstream missing message; invalid `expected content`, unknown named error. Pure L1 _ctx/_world/_current_file unused, no render/Args mutation/new signature. leading Length/justify Bool/linebreaks Auto|Str(simple|optimized) validate/transport lexical custom values preserving body/errors/order and last-name value_span or synthetic args.span. Hyphen policy boolean/integer/string diagnostic vocabulary is local exception to initial helper reuse, no global type_mismatch/type_name change. Justification/global selection/layout remain separate owner contracts, not constructor algorithms; later planner scope completes only its measured subset.

spacing only Value::Length including zero/negative/em→par.spacing unresolved abs+em in Styles; expected_length_error from eval/rules supplies Int unit hint/type vocabulary at last spacing value_span/args.span. This supersedes only old spacing accepted-without-effect scope. No font/region read/phase/API/default change. first-line-indent/justification-limits remain separate incomplete fields, no hiding all residual debt after one transport.

Validate hanging-indent Length before requiring/converting body, using named occurrence value_span/expected_length_error: invalid length wins over missing body, valid keeps body requirement. Final hanging refinement supersedes interim validate-without-transport: publish validated Length to Styles par.hanging-indent preserving abs/em/sign/order/span, without reevaluating Args/body or public representation changes. Actual physical paragraph shape is layout owner, not this constructor.

native_parbreak accepts no positional/named, returns Value::Content(Content::Parbreak); global/std kind function, repr `parbreak()`. Exact extra `unexpected argument`/`unexpected argument: foo`; markup blank-line syntactic path and repeated-collapse unchanged. No Content field/origin/new representation/layout authorization, no parsing shared with Par because no common fields.

The callable Par root has closed line namespace short public name line; native_par_line always `cannot be constructed manually`, no ParLineElem/query marker/Content variant. Settable fields numbering/number-align/number-margin/number-clearance/numbering-scope belong to eval and layout owners, not execution here. Preserve measured numbering string|none subset and complete functional-numbering specification as a separately gated extension: string|Func|none, callback exactly confirmed logical line number, canonical strong Content/none return, no flattening. Constructor never executes callback and manual call remains error. The original functional extension's explicit approval receipt remains unresolved; no unrelated gate is inferred.

## Acceptance and remaining scope

RED→GREEN Content/Str/leading/justify/body errors, Parbreak function/repr/extra/named/repeated-collapse; actual layout for spacing 30/2em/zero/negative in initial/intermediate/terminal, bad types/Int hint/span with no loss of unrelated styles/body. Reseal only this pair and paragraph owner after graph valid; preserve full suites/build/lint/strict-reverse lineage/diagnostic inventories. Type-success/Styles inspection alone doesn't prove physical indent/spacing. No raw-field generic reflection/all Par/first-indent/justification-limits/HTML/nested parity inferred. Functional par.line public/phase gate requires concrete receipt before new materialization; root namespace approval alone doesn't cover it. This internal parity correction follows ADR-0127 continuous flow: no new public field/signature, external flag/default, phase or realization order. Initial/continuation shape supersedes only the corresponding constant-width limitation. Certified Latin RTL remains subject to the nucleus conditions, without active BidiCursor/tracking or invented BidiSpan; every other prior limit remains. Off-page values/copies require frame/SVG inspection rather than equality of clipped extraction. Do not anticipate the separate R3-T1 scope.

Require RED→GREEN before implementation and source→layout/bilateral controls for relevant signs, boundaries, variants and restoration. Executing a grouped arm does not prove every alternative: closed nominal inline/flow-context classifications are intentional and need class/variant tests. Reseal only after V15/V26 are valid; run tests, build, Clippy/Rustdoc/fmt, reverse lineage and differential Tekt against pin1279707, under 12GiB/High8GiB/swap0/jobs1. No publication.

## Diagnostic catalog migration (ADR-0133)

Batch `batch3` (ADR-0133): the diagnostics of this unit are keyed messages (`CannotBeConstructedManually`, `MissingArgument`, `UnexpectedArgument`, `UnexpectedNamedArgument`, `ExpectedFound`, `Expected`), with typed arguments; the English text of each key is the language's text, confirmed against the pinned vanilla, and the invented Portuguese messages were replaced. The unit no longer builds message text. The test doubles of this owner follow the new `FileError::NotFound(path)` and keyed `World` signatures of ADR-0133; no production message of this owner changed. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Option contents (2026-12-11)

**Measurement.** Base `78f9e14b2` (clean tree; release binary SHA-256 `e49163fec05716aed994ea59c5e09f490a0249ee6270f40f051896daa51d4c14`) against the pinned vanilla `a6dcd82927b2a44bb089bc9151e29566e84e7d5a` (`lab/parity/vanilla.json`), 2026-12-11. `par(..)` ignored any value of `first-line-indent` and `justification-limits`, and `#set par` checked only their type. The pinned vanilla casts both dictionaries (`lab/typst-original/crates/typst-library/src/model/par.rs:446-620` and `:642-700`).

**Decided behavior.** Both functions report at the span of the whole option value and take other types as already checked.

- `check_first_line_indent`: `amount`, then `all`, when present, are a length and a boolean. Any other key is `UnexpectedKeyValid`/`UnexpectedKeysValid` over `amount` and `all`.
- `check_justification_limits`: `spacing`, then `tracking`, when present, are dictionaries that need `min` and `max` (`DictMissingKey`) and no other key. A `spacing` bound is a relative length whose ratio is above zero (`RatioMustBePositive`); a `tracking` bound is a length. The length of a `min` has no positive part (`LengthMustBeNegativeOrZero`) and that of a `max` no negative part (`LengthMustBePositiveOrZero`), in points and in em separately. These errors, and a wrong type of the bound, are nested in `LimitValueInvalid(key, field, reason)`, without hints. Keys outside `spacing` and `tracking` are refused last.

The constructor admits both options through the shared declaration check, so types and contents fail as in `#set par`. Neither option gains an effect here.

Approved on 2026-12-11 (“Continue com o próximo pacote de tekt-accepts”): vanilla-parity correction of option contents; reviewed and approved by the user on 2026-12-11 (“Sim, aprovo”).

## First-line indent field (2026-12-12)

`par(first-line-indent: …)` used to validate the value and then drop it.
After the same validation, a length or a dictionary is stored as the custom
`par.first-line-indent` on the Styled that wraps the Par, the way
`hanging-indent` is stored. It is a field of this paragraph: it is not a
set-rule declaration and does not change context reads of
`par.first-line-indent`. `00_nucleo/prompts/core/compiler/layout/paragraph_indent.md`
folds it over the declarations. `justification-limits` keeps its
validate-only path.

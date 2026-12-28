# L0 — wiring/tests/language_and_export_contract
Hash do Código: ab4fb948

**Layer:** L4
**Exclusive consumer:** `04_wiring/tests/language_and_export_contract.rs`

## Current evidence

- `04_wiring/tests/language_and_export_contract.rs:24` — `Transcript`.
- `04_wiring/tests/language_and_export_contract.rs:31` — `from_output`.
- `04_wiring/tests/language_and_export_contract.rs:39` — `success`.
- `04_wiring/tests/language_and_export_contract.rs:44` — `trim_transport`.
- `04_wiring/tests/language_and_export_contract.rs:50` — `run`.

These are local source anchors, not a new upstream parity measurement.
Reproduce discovery with `rg -n "fn |struct |enum |mod |pub use" 04_wiring/tests/language_and_export_contract.rs`.

## Owned contract

- Own only black-box language/export integration: float.is-nan identity/bound calls/casts/diagnostics; math attach/binom/mono/script morphology and geometry (no binom bar); HTML fields/DOM/attributes/escaping/void/nesting/feature-target separation; grid/table short names/public aliases/with/arity and absent nonpublic aliases.
- Compare public language observations, not implementation hashes, administrative catalogs, authorship or execution ordering. Any upstream comparison requires the independently verified current pin; archived earlier runs are not proof against it.
- Use isolated temporary fixtures and finite process limits. Default PNG requires safe-memory success and correct IHDR at 144 PPI (2 pixels/pt); missing output, signal or timeout is failure, not a tolerated result.

## Verification and boundary

Run `cargo test -p typst-wiring --test language_and_export_contract -- --test-threads=1` with the harness prerequisites above.
Ownership is strictly prompt-to-consumer 1:1 (ADR-0129); referenced owners do not share this prompt.
Preserve existing public contracts, defaults and pipeline phases. Referenced child owners govern their own implementations; dependencies do not create shared ownership.

## Oracle provenance and current reference

### Evidence

The 2026-10-13 audit at language_and_export_contract.rs:21 found a hardcoded
/usr/local/bin/typst. The historical provenance report showed it still referred
to an older pin while that audit targeted
`9f2b6e8715237cb086899a42873660fe744622e8`, tree
`6ab8bb9434b1bd4d44e1a10fbf1e407b3b86a1a4`; a fresh CI runner lacks that local
installation. This is harness provenance, not a language change or permission
to weaken observations.

At checkpoint `e2d7f6cdc93c5f6b948ca80167411d390ccc714d`, the 2026-10-17 audit of
`tools/ci/build_oracle.py:12–13` and `.github/workflows/ci.yml:37`, and official
`git ls-remote upstream HEAD refs/heads/main`/fetch retained in
`lab/results/construction/diagnostics/vanilla-resync-2026-10-17/`, identify current
commit `bd5ebec285505889e8ff1d4f68804ab147a699f3`, tree
`cac836c07e4dec2a89219370428292393a3216b5`. The missing-configuration message at
language_and_export_contract.rs:28 still named the earlier pin; required variable
and comparators did not change.

### Contract and acceptance

Require TYPST_VANILLA for the executable. Before use, independently verify the
current commit/tree/build recipe/executable SHA-256. CI builds a clean pinned
checkout and retains the receipt. Historical permission to use the earlier
ratified lab binary applies only to that historical snapshot; it does not replace
the current resync requirement. Missing configuration fails explicitly, with no
PATH, /usr/local/bin/typst or Crystalline fallback. Update only the configuration
message to the explicit current pin. Rerun against it without relaxed language/
diagnostic/morphology expectations or tolerances. Historical measurements do
not certify the new pin. This is continuous ADR-0127 test infrastructure, no
product public/default/compatibility/phase change; L0 first, owner-only resealing.

## Internal observation expressions

`clippy-expressions-2026-10-16/before.json.gz` retains sources/L0/HEAD/uncommitted
tree/status/diffstat/UTC, and initial-diagnostics.json retains suggestions/spans:
language_and_export_contract.rs:375 clippy::needless_range_loop and :580
clippy::ptr_arg. Uses/types were inspected before deciding; no new parity or
performance claim follows from internal Rust representation.

For viewBox iterate expected.iter().enumerate() over the four-coordinate array,
preserving indices, summary.0[index] comparisons, tolerance/messages; no zip that
silently truncates a short observation. In push_dom_node only stack changes
&mut Vec<DomNode>→&mut [DomNode], since only last_mut is used; roots stays Vec
for push. Preserve private callers/DOM/children. Continuous ADR-0127: no public/
default/phase/dependency/suppression change. L0 first, scoped resealing, unchanged
inputs/results/tolerances; selected-lint RED→GREEN then workspace suite/build/
all-target Clippy/fmt/Rustdoc/lineage; no syntax-mirror tests.

## Harness boundary

### Evidence

`lab/results/construction/diagnostics/tekt-v12-2026-10-16/before.json.gz`
retains HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, uncommitted tree/UTC,
sources/L0/configuration/lock/hashes/status/diffstat. Its 2077 hashes match the
final FrameItem checkpoint: the prior suite ran 8622 tests with zero failures
and seven ignored at that same state. gate-baseline-result.json records real RED
for 19 V12 before L0/code changes. items.json contains complete AST items and
classification.json records responsibility per unit. These are historical
measurements, not new parity or upstream-intent claims.

The linter identifies top-level enums/inherent impls in L4, including test support.
Scenarios, language fixtures and final product assertions stay in L4; independent
subprocess/filesystem/observation helpers belong to L3 test support. Do not move
the whole suite, hide declarations inside an L4 module to exploit shallow parsing,
exclude tests from lint, convert impls solely to evade the rule or change severity.

### Exclusive responsibility

Use `03_infra/tests/support/wiring/language_and_export_contract.rs`, owned exclusively by
`00_nucleo/prompts/infra/tests/support/wiring/language_and_export_contract.md`, for Transcript, Scratch, DomNode, ParsedDom, their existing impls and Drop.
Also transfer generic observation helpers trim_transport, decode_entities, tag_end, parse_open_tag, push_dom_node, parse_dom and visit_elements without algorithm changes.
Keep all scenarios and final observations in this L4 consumer. Import only
ParsedDom, Scratch, Transcript, parse_dom, visit_elements through a harness module with static #[path] to L3;
never use that module in the production library.

Recorded pre-transfer item anchors (historical, not current declaration locations):
04_wiring/tests/language_and_export_contract.rs:28 struct_item Transcript; 04_wiring/tests/language_and_export_contract.rs:34 impl_item Transcript; 04_wiring/tests/language_and_export_contract.rs:48 function_item trim_transport; 04_wiring/tests/language_and_export_contract.rs:126 struct_item Scratch; 04_wiring/tests/language_and_export_contract.rs:128 impl_item Scratch; 04_wiring/tests/language_and_export_contract.rs:141 impl_item Scratch; 04_wiring/tests/language_and_export_contract.rs:519 enum_item DomNode; 04_wiring/tests/language_and_export_contract.rs:525 struct_item ParsedDom; 04_wiring/tests/language_and_export_contract.rs:530 function_item decode_entities; 04_wiring/tests/language_and_export_contract.rs:538 function_item tag_end; 04_wiring/tests/language_and_export_contract.rs:550 function_item parse_open_tag; 04_wiring/tests/language_and_export_contract.rs:580 function_item push_dom_node; 04_wiring/tests/language_and_export_contract.rs:588 function_item parse_dom; 04_wiring/tests/language_and_export_contract.rs:650 function_item visit_elements.

### Acceptance and limits

This internal ADR-0127 harness separation does not put support into the L3
production library or CLI. pub(super) grants access only inside the test crate.
No public product API/dependency/flag/default/phase changes. The separately
ratified Published contract grants no other contracts. No new derives,
suppressions, hooks, cleanup policy, tolerance or verification fallback.

Preserve moved item bodies except minimum visibility for the parent test module;
Checks fields remain private where present. L3 owns its std imports, with no
use super::* or dependency on L4 logic. BIN, subprocess invocation/options,
scenarios/expectations and #[test] remain in L4; support does not read
CARGO_BIN_EXE_typst. Retain legitimate per-harness differences in prefixes,
messages, creation atomicity and cleanup.

Check restricted transfer replay, identical test functions/attributes/expectations,
valid 1:1 graph, no support in the productive library, V12 GREEN zero and complete
SARIF without new warnings. The original batch required workspace suite with
explicit /dev/shm TMPDIR and historical vanilla pin
`9f2b6e8715237cb086899a42873660fe744622e8`, binary SHA-256
`7fa91e57df43593beef70967898d776d69c8f593b1f324ccb552290821c171ea`.
That historical receipt does not certify the current pin; subsequent runs use the
ratified current oracle after independent recipe/source/tree/SHA verification.
Preserve all expectations/tolerances. Validate cargo build, workspace/all-target
Clippy -D warnings/-D unfulfilled_lint_expectations, fmt, Rustdoc -D warnings/four
indexes, strict V1/V5/V15/V26/reverse lineage and diff --check. L0 first; resealing
limited to authorized owners/code. Heavy jobs sequential under MemoryMax=12 GiB,
MemorySwapMax=0, CARGO_BUILD_JOBS=1; freeze sources/L0/configuration during commands.
No import-syntax mirror tests, unmeasured RAM/AI-gain claims or release publication.

## Approved text gradient package

Own the black-box cases of the owner-approved package in
`00_nucleo/diagnostics/text-gradient-fill-package-2026-11-24.pt-BR.md`: every
input route and scope asserts painted gradient in SVG and colored ink in PNG,
PDF emits its pattern, gradients in different paint roots stay distinct,
diagnostics for relative self match, and solid, invalid and tiling controls
keep their results. Process success alone is not acceptance.

### Gradient review regressions

The paginated decoration review on `f2c737125edd822ed6a8a1e4552607b2eee5db19`
records the source and omitted/wrong-page paint in
`lab/results/text-gradient-recheck/pages-probes.json`. Assert per-page SVG
stroke presence and paint for an explicit page break and normal overflow in
Underline, Strike and Overline. Assert the local paints on accented and
line-broken text in a single page, including the painted default-color space
between two runs of different paint. Keep the preceding undecorated content
outside the line stroke when text wraps. Keep an explicit stroke control.

Use the bilateral SVG cases from the gradient review over HEAD `88672ddc7d4e50019564ba14b7a6476e4cd35209`. Test an inner set gradient inside solid text and an inner set solid inside gradient text. Compare glyph fills in order and confirm the outer fill returns after the inner scope. For strike and overline, verify local gradient, solid nested under a gradient, mixed inline paints and explicit stroke precedence. Inspect painted stroke values. The raster owner tests bounded mask coverage and the review fixture exercises rotated text at 72 and 144 ppi.

## Approved calc numeric package

Own the black-box cases of `00_nucleo/diagnostics/calc-numeric-package-2026-11-24.pt-BR.md`:
conversions, extrema, Decimal divisions and clamp, non-finite propagation, norm and
erf, through the public eval command with independent expected values, messages and
diagnostic columns. Non-finite calc results reaching layout end as the operator
control does. Declared divergences are expected here, not parity.

## Approved value comparison package

Own the black-box cases of `00_nucleo/diagnostics/value-comparison-package-2026-11-24.pt-BR.md`:
NaN ordering errors, sorted families, stability and absence of panic, Int/Decimal
equality, dedup and negated equality. Declared divergences are expected here.

## Approved set contract package

Own the black-box cases of `00_nucleo/diagnostics/set-contract-package-2026-11-24.pt-BR.md`: admission errors with
span, warnings, scope, late insertion, folding, show-set, aliases and effect of the
declared properties against the equal explicit constructor, through PNG and SVG.

## Approved shapes package

Own the black-box cases of `00_nucleo/diagnostics/shapes-package-2026-11-24.pt-BR.md`: retained bodies and their effects, measured sizes,
constructor admission, declarations against constructors, show rules and boxes.

## Lists (2026-11-24)

Nested and contained lists start where their region starts; numbers align to a common
width; bodies share the first baseline with their label; constructors, declared
properties, show rules, fields and errors of `list`, `enum` and `terms` follow
`00_nucleo/diagnostics/lists-package-2026-11-24.pt-BR.md`.

## Approved grid and table package

Own the black-box cases of `00_nucleo/diagnostics/grid-package-2026-11-25.pt-BR.md`:
line positions in cells, content children and their errors with columns, fields and
representations measured on the pinned reference, gutters against equal explicit
tracks, per-cell arrays and functions against equal explicit cells, `set grid`,
`set grid.cell` and `set table` against the equal constructor, and explicit line and
cell positions.

## Approved methods and dates package

Own the black-box cases of `00_nucleo/diagnostics/methods-dates-package-2026-11-25.pt-BR.md`:
type functions called on values, their errors, date arithmetic including the
out-of-range error where the pinned reference crashes, unit conversions and selector
representations, with values measured on the pinned reference.

## Approved layout family package

Own the black-box cases of `00_nucleo/diagnostics/layout-package-2026-11-26.pt-BR.md`:
`v` against equal paragraph spacing, weak and fractional forms, placements that end a
paragraph, every declared layout property against the equal constructor, raw tabs and
theme errors, figure gap and outlined, page parity and block quotes.

## Grid headers and footers package

Empty `grid.header()`, `grid.footer()`, `table.header()` and `table.footer()` are accepted, as in the language; the arity transcript keeps only the cell constructors.

Approved on 2026-11-26 (“Aprovo A–D”): `00_nucleo/diagnostics/grid-headers-package-2026-11-26.pt-BR.md`.

## Diagnostic catalog migration (ADR-0133)

Batch `batch3` (ADR-0133): the diagnostics reported through this unit are keyed messages, so its tests assert the key and arguments through `described` (or the rendered text where a legacy path still reports text) instead of reading `.message`. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

Batch `batch3` (ADR-0133): `grid.cell()` and `table.cell()` without a body report the language text `missing argument: body`, which replaces the invented Portuguese message in the expected transcript. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

Batch `batch7` (ADR-0133): the set-admission check reads the English warning `has no effect yet`, the text of the Crystalline-only key `SetPropertyNoEffect`, instead of the earlier Portuguese wording. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Raw syntax and theme files (2026-12-17)

**What must hold.** `layout_constructors_take_their_arguments` expects a missing theme file given to `raw` to fail with `file not found`, as the language does; theme files are no longer refused. The behaviour and the measurement are in `00_nucleo/prompts/core/compiler/stdlib/structural/markup.md` (section of the same date).

Approved on 2026-12-17 (“B1 completo”; this test and its prompt: “Sim, atualize”): vanilla-parity correction of raw syntax and theme files, reversing the earlier refusal of theme files; reviewed and approved by the user on 2026-12-17 (“Sim, aprovo”).

## Float bound of rounding calls (2026-12-17)

**What must hold.** `calc_conversions_never_saturate` expects `calc.floor`, `calc.ceil` and `calc.trunc` of the float -2^63 to fail with `the result is too large`, replacing the earlier expectation that they return `int.min`. Behaviour and measurement in `00_nucleo/prompts/core/compiler/stdlib/calc/numeric.md` and `00_nucleo/prompts/core/compiler/stdlib/calc/round.md` (sections “Float bound and error position of rounding calls”, 2026-12-17).

Approved on 2026-12-17 (“Siga com o E1”): vanilla-parity correction of the float bound and the error position of `calc.floor`, `calc.ceil`, `calc.trunc` and `calc.quo`, replacing the owner statement of 2026-11-24 that the float -2^63 is accepted, without a pipeline phase change; reviewed and approved by the user on 2026-12-17 (“Sim, aprovo”).

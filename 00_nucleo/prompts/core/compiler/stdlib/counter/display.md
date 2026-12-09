# L0 — Counter display
Hash do Código: 5177a047

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/page-counter-snapshot.toml sha256:49304f0982abfe05ab825b90082a3448976340a8eacfeee2daa7c7a343013bde
- 00_nucleo/prompts/_nuclei/realization-order.toml sha256:958649ea9ebdd471f101874ff8cf94feb995ee037c43eb6e2f1d1ad19a151ef3


**Layer:** L1
**Exclusive consumer:** `01_core/src/compiler/stdlib/counter/display.rs`
**Architecture:** ADR-0107, ADR-0108, ADR-0109, ADR-0127, ADR-0129, ADR-0130.

## Evidence before decision

compiler/stdlib/counter.rs:666–845 contains display location/value/both/numbering/
callback policy; :304–315's native wrapper preserves public entry. This is tree
structure at commit 320c2149b, not performance comparison or upstream intent.

## Exclusive contract

Receive the facade's same Counter, arguments, scopes, context, Engine and span.
Validate contextual location/named arguments in the existing order; obtain
filtered history from the sibling owner; observe CounterAt/CounterTotal at the
same points; apply default numbering, explicit pattern or callback in the same
order and return the same Content/diagnostic. Public wrapper/counter_display
remain in the facade with unchanged signatures. Preserve defaults/casts/eval
phase. Acceptance retains text/content/spans/errors/warnings/call order for
implicit/explicit pattern, callback, both and filtered counters, with build,
focused tests and lint passing.

## Causal filtered-counter order

At HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, CounterRegistry::value_at,
StateRegistry::value_at, before/after queries and counter events compare
Location.as_u128. Realization prepares identity before transforming, so the number
no longer orders originals/products. CLI probes and
single_evaluation_counter_follows_causal_order retain evidence in the
implementation diagnostic. Apply the pinned realization-order nucleus; keep
historical fallback only without recorded order. A filtered counter prefix at
Location uses the introspector's causal ordinal, never raw identity order.

## Logical-page display resolution

### Evidence before decision

At HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, working tree recorded in
`lab/results/construction/diagnostics/contexto-page-display-2026-10-05/before-state.json.gz`,
#context counter(page).display() prints 0 versus historical vanilla pin
`9f2b6e8715237cb086899a42873660fe744622e8` printing 1. counter/display.rs:61–77
reads only CounterRegistry; counter.rs:378–390,463–482 already resolves get/at
using physical Location and logical PageStore. Upstream
introspection/counter.rs:271–291,456–472 shares resolved state for display_at/at.
Diagnostic receipts retain CLI evidence.

### Current responsibility and acceptance

Apply the facade's private page_counter_value for current display when
CounterKey::Page has realized Location/logical page. Without that view preserve
history/causal fallback; never invent page 1. Other keys retain history/order.
The observed CounterAt value is the value used by pattern/callback, coherent
with get/at replay. Preserve callbacks/patterns/validation/errors/public signature/
phase. The original CounterTotal/final scope-out is superseded only by the
ratified snapshot contract below; never use one bundle PDF's final state to
fabricate another's total.

Default/explicit pattern and callback use the occurrence's logical page;
pagebreak increments and a predocument update is honored; get/at stay coherent.
String/heading counters receive no physical page. Require integrated RED→GREEN,
existing counter/context tests, ratified-pin CLI and build/lint. Do not reduce
stabilization cycles/budget.

## Ratified realized Page snapshot

### Evidence before decision

HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`; exact working tree/binaries are in
`lab/results/construction/diagnostics/contexto-page-total-2026-10-05/measurement.json.gz`.
single prints B1/0 F0 versus B1/1 F1; two-page total/final 0 versus 2; initial
update 7 keeps total 7 versus 8; an intermediate update changes the previous
page (7/7 and 8/7 versus 1/7 and 7/7); final step prints final 1 versus 2.
Bundle prints 1/7 in its first PDF versus 1/1, final 7 in the second versus 8;
mixed HTML returns 1 versus 7. Historical paged.rs:360–365,840–913 uses the last
update as every page's start; context_stabilization.rs:969–1010 does the same by
body. compiler/stdlib/counter.rs:490–513 and counter/display.rs:96–110 read the
global causal final. Vanilla pin `9f2b6e8715237cb086899a42873660fe744622e8`,
introspection/counter.rs:246–254,730–773,934–963 combines document scope, updates
and physical advancement. This is language parity, not a requirement to copy
upstream memoization.

### Ratification and current contract

The human confirmed
`lab/results/construction/diagnostics/contexto-page-total-2026-10-05/l0-manifest.json`,
SHA-256 `1af5de11b1bbbe41cc59b907fdfafc21d98b6aab63fc1db0bfb1a028329ef66e`.
Its ADR-0127 gate is satisfied. Thus the page-counter-snapshot nucleus supersedes
the historical final scope-out for this unit. The public contract and page-aware
update realization were approval-gated; the archived preapproval instruction is
not a new pending gate. Subsequent internal clarification follows continuous
flow, L0 before code and RED→GREEN.

Preserve existing signatures, cycles and budget; do not guess page/total before
a known snapshot. Page readers use the realized snapshot at their Location when
present: current get/at/display reads page_counter_values; final/both reads
page_counter_final_values for the relevant contextual Location. Until then retain
the existing causal fallback without mixing partial input and another generation's
total. CounterAt/CounterFinal/CounterTotal replay uses that same resolution,
including errors and empty state. Other keys remain unchanged. The older logical
PageStore view cannot repair absent snapshots by inferring the final PDF.

## Exhaustive numbering-style lookup

### Evidence before decision

At baseline HEAD `91ea6ee911`, `compiler/stdlib/counter/display.rs:124-133`
uses string-specific, bare-Kind-specific and Page-specific style keys. Its final
wildcard represents the eleven current non-Kind Selector forms, not an unknown
CounterKey. `entities/selector.rs:28-79` defines those forms; `render:59-113`
reads and observes the complete counter key before selecting a numbering style.
This source measurement is structural evidence, not a claim of complete upstream
counter parity.

### Contract and acceptance

Keep CounterKey exhaustive and decide inside Selector explicitly: Kind uses its
lowercase kind numbering key; NativeElement, Element, Label, Location, And, Or,
Regex, Where, Within, Before and After use `counter.numbering.pattern`. Preserve
full selector identity for history, filtering and context replay; do not normalize
these keys to a base Kind or change default discovery. String and Page keys retain
their existing paths. Context/location/named-argument validation precedes reads;
CounterAt/CounterTotal observations, explicit patterns and callbacks remain
unchanged. Tests must distinguish kind versus generic style keys, preserve
filtered identity and check context/errors/callback output. Require attributable
future-Selector exhaustiveness failure at this nested decision. Internal nominal
coverage follows ADR-0127 continuous flow with no public/default/phase change.

## Diagnostic catalog migration (ADR-0133)

The error and hint messages built in `counter/display.rs` are keyed messages (`SourceDiagnostic::error_key`, `with_hint_key`) instead of hardcoded text. Their English text is the pinned vanilla text for the same situation, kept in the L2 catalog (`02_shell/locales`), with a Portuguese translation; keys with no vanilla counterpart are documented `Crystalline-only:` on the key. Text that comes from outside the compiler is carried as `MessageArg::External`. Tests assert the key and arguments. The test doubles of this owner follow the new `FileError::NotFound(path)` and keyed `World` signatures of ADR-0133; no production message of this owner changed. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Figure, counter and introspection parity (2026-12-07)

Measurement and the full section list are recorded in `00_nucleo/prompts/core/compiler/eval/rules/apply.md` (same section). **Measurement.** Vanilla resolves an automatic numbering as the `numbering` field of the heading, figure, equation or footnote at the displayed location when the counter is that element's, then the style, then `"1.1"`, and applies the numbering with a context at that location when `at` is given (`lab/typst-original/crates/typst-library/src/introspection/counter.rs:290–333`, `:420–446`). At base `render` (`01_core/src/compiler/stdlib/counter/display.rs:105`) read only the `{key}.numbering.pattern` style, so `counter-display-matching-numbering-full` rendered `a) 1 0 1` and `fig.counter.display(at: fig.location())` rendered `1` where vanilla renders `1.a` (`counter-display-at`).

**What must hold.** Without an explicit numbering, `matching_numbering` takes the element at the displayed location from the introspector; when the counter key is a Selector whose base (`Kind`, `NativeElement` or `Element`, through `Where`) names that element's function among heading, figure, equation and footnote, and its snapshot has a string or function `numbering`, that numbering is used. An explicit string or function and a matched numbering are applied by `apply_numbering`: a function runs with `in_context` and the displayed location as current location, restored afterwards; a string goes through `format_pattern`. Otherwise the existing style keys and join apply. This replaces “explicit patterns and callbacks remain unchanged” for callbacks (they now see the displayed location). RED-first test: `display_uses_the_numbering_of_the_counted_element_at_the_location`.

Provenance: base commit `c68510984` (clean tree), release product binary SHA-256 `a64b315aed05de23a6cd7cace4eac80b66822103df4c69849fb222efb5595c74`; after: uncommitted working tree of this package (files listed by `git diff HEAD --stat`), release binary built from this sealed tree (its SHA-256 is recorded in the package report); pinned vanilla `a6dcd82927b2a44bb089bc9151e29566e84e7d5a`, SHA-256 `e36333ee02be2066646ad632996d92468af9a60b834c6e518ce00ccf3221bb3b`. Every section of `lab/typst-original/tests/suite/**/*.typ` ran with the standard preamble from a scratch directory under `lab/typst-original/tests`, removed afterwards.

Approved on 2026-12-07 (“Sim, continuar”): vanilla-parity correction of figure fields, counters and introspection without a further pipeline phase change.

## Context reuse convergence parity (2026-12-09)

Measurement: vanilla resolves the automatic numbering of `counter(page)` as the page numbering at the displayed location (`CounterKey::Page => loc.page_numbering(engine, span)`, `lab/typst-original/crates/typst-library/src/introspection/counter.rs:290–298`). At base `b2727bb0e` `matching_numbering` (`01_core/src/compiler/stdlib/counter/display.rs:196`, called at `:105`) returns `None` for every non-Selector key, and `render` fell back to the `page.numbering.pattern` style key, which is never set, so `#context counter(page).display(at: <first>)` on a page numbered `"(i)"` printed `1` where vanilla prints `(i)` (`introspection/counter.typ:counter-display-matching-numbering-page`).

What must hold: without an explicit numbering, `counter(page).display()` reads `page_numbering` of the displayed location from the introspector, observed as the contextual read `LocationPageNumbering`, and applies a string or function result through `apply_numbering`. A page without numbering keeps the existing style keys and join. Other keys keep `matching_numbering`. Test (RED at base, GREEN after): `page_counter_display_uses_the_page_numbering_at_the_location`.

Provenance: base commit `b2727bb0e4b0e361c6a147f2f7d7a7c0d5dae7ec` (only the files of this package changed, listed by `git diff HEAD --stat`), base release binary SHA-256 `09e4cfc3966b082884b48a55b0aa604431ec6d9e453579f622d4bc80b7ec7b27`; pinned vanilla `lab/typst-original/target/release/typst`. Every section of `lab/typst-original/tests/suite/**/*.typ` ran with the standard preamble from a scratch directory under `lab/typst-original/tests`, removed afterwards.

Approved on 2026-12-09 (“Contexto ADR-0072”): vanilla-parity correction of context convergence without a pipeline phase change; reviewed and approved by the user on 2026-12-09 (“Aprovar e commitar”).

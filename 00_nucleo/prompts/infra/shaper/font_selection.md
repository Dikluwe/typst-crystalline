# L0 — infra/shaper/font_selection
Hash do Código: 36e57666

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/fonts/bidi-visual-identity.toml sha256:b234a166cefeba71803da8bcc3cb5e3daf4d7bed8313f5883bcc7bf12bf95f15
- 00_nucleo/prompts/_nuclei/fonts/fallback-selection.toml sha256:934979e5e3d19d62b8dff899dcc462783b0522bf8bbde4c2bdbd1385e4c7f949
- 00_nucleo/prompts/_nuclei/fonts/shaper-primary-cache.toml sha256:4b54a922e743e872fd4806c103368a9ccd3b2b736a54eeb7de8f5d1a4b9630ab


**Layer:** L3
**Exclusive consumer:** `03_infra/src/shaper/font_selection.rs`

Pinned Tekt dependencies (canonical linter metadata):

```text
```

## Current evidence

- `03_infra/src/shaper/font_selection.rs:16` — `primary_candidates`.
- `03_infra/src/shaper/font_selection.rs:116` — `CandidateSet`.
- `03_infra/src/shaper/font_selection.rs:326` — `intern_fallback_slot`.
- `03_infra/src/shaper/font_selection.rs:363` — `split_run_by_font`.
- `03_infra/src/shaper/font_selection.rs:439` — `is_p1404_format_control`.

These are local source anchors, not a new upstream parity measurement.
`lab/results/construction/diagnostics/shaper-prompt-audit/results.json` demonstrates sparse scoring against the wrong slots and a same-face Latin/Greek run merged across its script boundary.
Reproduce discovery with `rg -n "fn |struct |enum |mod |pub use" 03_infra/src/shaper/font_selection.rs`.

## Owned contract

- Own FontList resolution, primary/class/MATH fallback, lazy coverage, similarity preference, dense local interning and script/font segmentation. Measurement and emission use the same primary chain.
- Try declared families with the actual TextStyle variant; accept only readable faces. If none resolve, consume the shared class fallback catalog before global fallback. Catalog spelling/order belongs to `00_nucleo/prompts/infra/fallback_fonts.md`.
- In the existing resolved-declared-list branch, append the math chain when style.math or a primary face has MATH; do not invent a second append branch. Family names do not define math content semantics.
- Global candidates come from World::candidates_for_char, are lazily loaded and confirmed by glyph lookup. Preserve longest-covering-run preference, with FontBook similarity using the first resolved primary to break existing preference ties. Never load uncovered catalog entries or intervening slots.
- The local fallback vector is a sparse interner: one dense local position per distinct global slot; result indices use primary.len()+local position. Resolve through that candidate's associated slot, never treat the local index as a global FontBook index or allocate proportional to the greatest slot. Translate candidates to their associated global slots before FontBook scoring, then translate the selected global slot back to its local candidate position without loading intervening faces.
- U+2060 and the explicit bidi set from the pinned bidi-visual-identity nucleus stay in authored content and bypass coverage lookup, joining the current sub-run or first primary when isolated. Shaping/export owners govern placeholder removal and visual Unicode identity; other invisible characters are not generalized.
- Common/Inherited scripts inherit the active script, initially the first non-generic script in the bidi run when one exists. Update the active script when transitioning; a script or font change splits the sub-run even if both scripts use the same face. Preserve original cluster offsets and existing missing-glyph fallback, without a new color-font/render policy.

## Verification and boundary

Verify this unit through its existing family/CLI tests when validating behavior.
Ownership is strictly prompt-to-consumer 1:1 (ADR-0129); referenced owners do not share this prompt.
Preserve existing public contracts, defaults and pipeline phases. Referenced child owners govern their own implementations; dependencies do not create shared ownership.

## Common fallback, controls and last-primary reuse

### Evidence

Upstream text/mod.rs:1083–1101 appends common family chain and inline/shaping.rs:904–948
tries explicit families before global fallback. correcao-rtl-restante-2026-09-29/
after-leading retains six Hebrew probes with 7.68pt divergence: pdffonts finds
Libertinus Serif in vanilla, Noto Sans Hebrew globally in Crystalline, despite
Libertinus coverage. Inferred cause is omitted common chain after resolved primary,
refuted by remaining face/position difference with chain included. Observable
typography, not byte equality, is the criterion.

controles-bidi-pdf-2026-10-06/first-raster.json observes notdef over A in
control-ltr-lri; second-verification.json.gz observes changed face/2.7662pt
divergence in control-ltr-pdi. font_selection.rs:452–454 recognizes only three
controls, :396–416 coverage-queries others. The hypothesis is refuted if keeping
controls on primary subrun without coverage lookup fails to fix it. Internal
ADR-0127 expands only pinned explicit bidi set, preserves U+2060/other character
policy, no API/phase/unsafe.

The full primary-reuse measurement/refuters at
`00_nucleo/prompts/infra/shaper/cache.md` precede this consumer's cache decision:
selection/order are language, repeated lookup is mechanics; exact complete-key
and fresh-result controls are mandatory, no inferred hit/performance from hashes.

### Contract and acceptance

After readable declared families append common ordered catalog with slot dedup.
Declared primary stays first; math chain before common; class recovery when none
resolve retains its policy; global coverage/similarity follows all explicit chains.
Measurement/emission share order. Explicit pinned bidi controls remain on current
primary subrun without coverage query; no generalization to other invisible chars.

Under shaper-primary-cache, primary_candidates compares complete equality before
rebuilding. Miss executes full existing algorithm; publish only nonempty result
without any None entry in face map. Conservative eligibility leaves negative-slot
cache unchanged; prior valid last entry may survive unpublishable request. Return
independent candidate Vec, preserving global coverage/script/instancing/run keys.
RED repeated-query and order/regex/variant/math/new-instance/failed-face refuters
must match fresh controls. Internal continuous ADR-0127 keeps API/default/phase.

## Internal expressions

`ci-simplificacoes-2026-10-14/before.json.gz` retains source/owner/spans/HEAD/dirty
state/UTC/diffstat at :66, 131, 302, 350; red.log selected errors/types checked under
1.92.0. Optional MATH/coverage predicates use is_some_and, absent false, same query
only on Some. Remove only u16→u16 units_per_em casts, preserving max(1). Keep order/
identity/fallback/lazy load/script split/cache/coverage heuristic. L0 first/scoped
seals, no public/default/phase/unsafe/dependency/suppression, unchanged functional
fixtures/expectations/tolerances, selected-lint RED→GREEN/full suite/build/all-targets/
Rustdoc/fmt/lineage/full inventory; no simplification-mirror tests.

`avisos-clippy-tekt-2026-10-15/before.json.gz` retains sources/owners/HEAD/tree/UTC/
diffstat; selected-red.json records diagnostics at :129 reborrowed variant and
:660 fixed-case Vec. Pass variant directly to select_pattern; in
changed_families_variants_and_math_match_fresh_in_both_orders use fixed-size array
with same cases/orders/iterations/expectations. No resolution/coverage/cache/
segmentation change; selected GREEN then existing suite/build/all-target Clippy/
fmt/doc/lineage with scoped seals, no new suppressions/syntax-mirror tests.

## Measured R3 geometry correction — 2026-10-23

### Measurement before decision

`lab/results/math-geometry-r3-2026-10-23/{baseline.json,baseline-source.json.gz,before/receipt.json,reductions/receipt.json}` retain the received R2 state, UTC, dirty HEAD/stat, full source map, exact inputs, binary hashes and commands. Oracle is commit `bd5ebec285505889e8ff1d4f68804ab147a699f3`, tree `cac836c07e4dec2a89219370428292393a3216b5`, SHA-256 `9b2373155e9c05bbb0daf5755bf4be88a11e64bd6b4f8b376648fa27303373b9`. Seven of 19 render probes fail 0.001 pt: five at 0.92119 pt vertical, unicode at 2.136005 pt, and selected-multichar at 0.492 pt. Isolated alpha without show has the same vertical error; adjacent ordinary text refutes a show-specific cause. Markup base and variation form both select NewCMMath rather than oracle FreeMono. Symbol arrow has omitted per-letter italic correction; sum happens to match.

Pinned `math/mod.rs:49–102` admits the normalized inline frame; `math/ir/resolve.rs:326–358` resolves each Symbol grapheme to a glyph; `inline/shaping.rs:929–936` uses ordinary fallback without inferring math from a font table. Current `equation.rs:49–52` installs the outer text strut before measurement, `math/layout/mod.rs:1354–1373` treats an entire Symbol as one glyph run, and `shaper/font_selection.rs:66–70` injects math fallback for ordinary DejaVu Sans because it has MATH. Coordinates, selected visual glyphs and source identity are observable output; storage/algorithm are mechanics. These are internal parity corrections under continuous ADR-0127, with no public contract/default/phase/compatibility change. Refutation requires bilateral PDF and SVG coordinates, adjacent-text, ordinary base/variation and grapheme controls; a passing glyph count alone is insufficient.

### Exclusive obligation
Activate the additional mathematical chain only from explicit math mode. A primary MATH table is a font capability, not a language-mode signal; declared math families remain declared first even outside math. This clause supersedes the earlier primary_has_math trigger, not declared-family order or explicit math fallback. Keep authored variation selectors attached to their base when evaluating run coverage, without preferring a different font solely for a selector's cmap entry; preserve the complete text for the shaper's variation selection. Use the same finite Unicode selector ranges as the existing font-metrics predicate (FE00–FE0F and E0100–E01EF), without widening the format-control set. Preserve global similarity, dense slot interning, cache keys, script boundaries and bidi controls. Test a MATH-capable body primary, true/false mode cache transitions and base-plus-selector run identity.

Require actual RED→GREEN, scoped resealing with valid V15/V26, full workspace validation, unchanged 0.001 pt bounds and preservation of received changes.


## R8 read-only selected-face access

Evidence: red-cache-multiline.json/log under the R8 diagnostic root confirms
native-feature cache contamination, while the snowman refuter confirms the
existing longest-covering selection must stay unchanged. Add only a descendant
read-only accessor to the existing FaceCache for an already selected global slot.
Do not select/rank/intern a different candidate, reload a cached face, apply axes
to the cached base or expose a new public API. The shaping owner clones the face,
applies its existing variations and owns feature certification. Full selection,
font-cache, warm/cold script and workspace/lineage tests remain required.


## Ratified selective-font consumers — 2026-11-12T19:19:44.102371+00:00

Measurement before decision: structural/repeat2/receipt.json isolates about 13ms
of catalog freshness work, not a safe optimization. selection-proof/receipt.json
checks actual prefix metadata/bytes/indices and minimum-score winners; impact.json
identifies eager chain and late PDF requests. Source font_metrics/resolution.rs:95
and shaper/font_selection.rs:73 construct unused later families; shaping.rs:302,542
and pipeline/resources.rs:214 demand full book for individual selection/metadata.
The approved World query contract now has default-method GREEN; foundation RED
proved ordinary prefix selection unnecessarily invoked the full loader, and GREEN
removes that demand with stable paired immutable data. No new performance is yet
claimed. User explicitly authorizes this candidate only in RAM, no integration.

Selective queries preserve complete current selection/metadata/bytes. A private
first-primary lookup follows the unchanged ordered declared-family/readability
policy; if none resolves, use the existing class fallback then common list. It
is NOT a complete-chain result and never enters a PrimaryResolution cache.
Existing complete functions/caches remain the fallback and regression oracle.
No family-name/phrase/fixture/paragraph-count special case, negative memoization,
cache lifetime extension, new public method, dependency, unsafe, phase or mode.
This narrowly supersedes previous mandatory eager full-chain query order only
where the result is proven unchanged, not source font/fallback/script semantics.

For ordinary metrics that use only the first readable face (vertical/edge/cap
properties), query that face directly. For direct ordinary text advance, a first
face with nonzero cmap coverage of every authored character already wins the
existing per-character covering_text rule. Math/native scripts/uncertain coverage
keep the full route. This proof concerns the unchanged direct-metric operation;
it is not certification of a raw shaping result.

Shaping may use a one-face primary vector only when non-math, non-superscript,
non-subscript and not a resolved BidiSpan occurrence. Prove full authored-text
nonzero cmap coverage in the first readable face; then run the EXISTING bidi and
script segmentation with that sole candidate and the existing raw owner, actual
ordered axes, language, direction, script=None/features=[] policies. Require
nonempty raw results and no zero glyph. Actual emission/measurement uses the same
unchanged segmentation and raw inputs and can hit the exact current-compilation
raw store. Any failure/uncertainty uses the unchanged full primary chain before
producing output. No partial primary result is cached as complete. No adjusted
glyph/position/width/cache-key changes. This certificate covers each original
sub-run, not a whole-text shape used to bypass script segmentation. Terminal
measurement keeps its current output algorithm; using the raw store for the
additional ordinary certificate does not replace its existing terminal policy.

RED first: complete ordinary PDF compilation must not invoke a full-catalog
loader, including metrics, shaping, metadata and export-resource resolution.
Verify full path on uncertain/default/regex/mutable/missing/longest-run cases;
keep existing snowman, scripts, math, axes, raw identity, missing-face and cache
controls. A successful prefix followed by a fallback request must match a fresh
full result and not poison complete caches. Full source/font-update/PDF/SVG/raster
controls and paired release CPU/allocation measurements remain required.

Exclusive owning obligation: Own first_candidate for the existing declared/class/common order and face readability. It returns one candidate, never writes primary_resolution and does not infer coverage. Existing full-chain resolution uses selective individual queries but preserves every family/order/dedup/cache eligibility. Keep all existing covering_run longest-run and script machinery. Single fallback metadata query may use font_info; global coverage/scoring remains full.


## Laboratory first-query reuse correction — 2026-11-12

Evidence precedes decision: fontdemand-fallback-comparison/freeze.json and summary.csv record unchanged release d7c9024946a3ffde6f5ca0825829eeff29c7b17f60ce26b6ef69670a0e39c7a8 regressing in system and nonminimum-variant workloads. resolution.rs:first_primary and font_selection.rs:first_candidate query World again whenever no complete chain was populated; the selective successful path never populates that chain. phase-counts/receipt.json records 1115 certifications for 113 actual shapes on layout, not a timing attribution.

Keep a DISTINCT latest successful first-readable-query result, scoped exactly like the existing per-compilation face/metrics cache. Key by exact full ordered FontList (optional for metrics) and effective FontVariant. It answers only first-face queries and can never substitute for a complete primary/fallback chain, glyph coverage, bidi splitting or raw-shape certification. Store only key, slot and units-per-em; no additional bytes, global state, cross-World/compilation reuse, negative selection cache or public API. Query/read without holding the metrics selection lock. Do not publish if any earlier selected face failed loading/parsing; shaper conservatively refuses while any existing face-cache failure is present, preserving its old negative-face policy. Existing full-chain hits remain usable and take precedence. New starts empty; metrics Clone shares first-query state only with the same World. Size/color/language/axes retain existing downstream application.

Continuous ADR-0127 internal repair. Require counter RED before implementation; repeat hits do not query catalog, keys and Worlds remain isolated, failed faces keep prior retry policy, and subsequent full-chain resolution equals fresh output. Preserve whole-PDF no-acquisition control, all prior semantic tests and font freshness. Rebuild/lint/paired nominal and forced-full regressions before acceptance; laboratory only.

Exclusive obligation: Own first_candidate reuse/publication and its tests; preserve complete-chain, longest-run, script, raw-shape and full fallback behavior.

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

## Diagnostic catalog migration (ADR-0133)

The test doubles of this owner follow the new `FileError::NotFound(path)` and keyed `World` signatures of ADR-0133; no production message of this owner changed. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Equation font (2026-12-17)

**What must hold.** With `TextStyle::no_fallback`, `primary_candidates` uses only the families of the font list, and `CandidateSet` does not search the font book for a character the candidates do not cover. The behaviour and the measurement are in `00_nucleo/prompts/core/compiler/layout/equation.md` (section of the same date).

Approved on 2026-12-17 (“C2 completo”): vanilla-parity correction of the equation font, its fallback and its diagnostics; reviewed and approved by the user on 2026-12-17 (“Sim, aprovo”).

## Unresolved families use the common chain first — 2026-12-25

**Measurement** (base `a3b3a1d923`). `#text(font: "No Such Family")[Hello]`
draws Libertinus Serif in vanilla (`typst-library/src/text/mod.rs`,
`families()`: the declared families, then Libertinus Serif and the emoji
families) and drew DejaVu Sans here, because the class catalog was consulted
before the common chain. The advances differ, so lines and pages differ.

**Decided behavior.** Declared families, then the common text chain. The class
catalog of `00_nucleo/prompts/infra/fallback_fonts.md` is a recovery step only,
reached when neither resolves a readable face. Measurement and shaping follow
the same order. This supersedes the earlier statements that the class catalog
precedes the common list. In math mode the additional chain applies only when a
declared family resolved.

Prepared on 2026-12-25 after the request (“Sim, nova rodada”): vanilla-parity
correction of the face used for unresolved families, without a protected
contract or pipeline phase change; reviewed and approved by the user on 2026-12-25 (“Sim, aprovo”).

**After.** Base `a3b3a1d923` plus this change, binary SHA-256 `5c0b39d5d71c…`,
upstream suite on 2026-12-25 against the same-base binary: 14 more sections
match, 2 more are near, 2 differ less. One section, `eval-in-show-rule`, moves
from near to visual: its emoji-only line takes the height of the primary face
instead of the emoji face, a difference present on the base
(`A / 🌊 / B` gives the same page height before and after, 2.7 pt short of
vanilla) that the DejaVu face used to offset.

`is_p1404_format_control` is also consumed by the line edges of
`00_nucleo/prompts/infra/font_metrics/fallback.md` (2026-12-25).

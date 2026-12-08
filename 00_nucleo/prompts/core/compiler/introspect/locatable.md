# L0 — introspect/locatable
Hash do Código: ad11c0bd


Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/content/source-origin.toml sha256:059eb35863a413593c98fb7195a521e3d019dadf461433e9c42422218be89065
- 00_nucleo/prompts/_nuclei/content/symbol-identity.toml sha256:5060f0989415e92d54eab2a82afd84ba11472aef635d15830f9fb6ee3469aea9


## Measured Source and OutlineEntry alignment

### Source evidence before decision

HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, uncommitted working tree;
`lab/results/construction/diagnostics/tekt-v16-introspect-origins-2026-10-16/before.json.gz`
retains UTC/status/git diff HEAD --stat/full sources/hashes. Value has 39 variants,
Content 120. eval/mod.rs:956 has latent None fallback T027; layout/realized.rs:14–45
has implicit predicates/other binding T158/T160, :77–130 implicit-false if-let
chains. extract_payload.rs:18–98 does not normalize Source while locatable.rs:21
classifies its body. The pinned source-origin nucleus requires transparency and
one occurrence. Hypothesis requiring precode RED: Source(Heading) returns None
and Located(Source(Heading)) loses preparation proof. traversal.rs:79 already
handles Source transparently. No inferred upstream intent or fresh vanilla
parity; the first audit deliberately did not close OutlineEntry.

### Later OutlineEntry evidence and supersession

`lab/results/construction/diagnostics/tekt-v16-introspect-walk-2026-10-16/before.json.gz`
retains the same HEAD/uncommitted state, UTC/exact diffstat/source hashes/binaries.
measurement-before.json/measurement-fields-before.json at historical pin
`9f2b6e8715237cb086899a42873660fe744622e8`: direct entry appears once, synthesized
once, mixed twice; Tekt direct query loses it (0 vs1), mixed loses direct (1 vs2),
and direct body() errors `cannot outline heading`. outline_entry.rs:61 accepts
only raw Heading in body; :99 supplies NativeElement; extract_payload.rs:148
drops OutlineEntry; walk.rs:805 treats it terminal; outline_entries.rs:38–61
synthesizes post-walk. map_content visits element/fill (traversal.rs:221), used
by realized.rs:139–281 to certify origins: test a Located referenced Heading
without confusing it with a rendered descendant. Pinned outline.rs:472–481
declares OutlineEntry Locatable. This measures language semantics/morphology/
errors, not Rust/byte/PDF mechanics. Wrong query/fields/body, phantom headings,
duplicates or synthesis/order/label regressions refute the correction.

The later decision supersedes only this owner's earlier pending OutlineEntry
alignment caveat. Historical investigation remains in the archived original;
Dynamic still depends on its own kind/payload boundary. No universal proof of
all variants follows from scoped alignment.

## Ratified Source occurrence boundary

Prior `lab/results/construction/diagnostics/table-origens-d08b3c2-2026-10-07/baseline.json.gz`
retains HEAD/working tree/UTC/sources/argv/binaries at historical pin
`9f2b6e8715237cb086899a42873660fe744622e8`. The transparent operation already exists
in ShowRecipe/Located/Realized paths; Source must not leak as an observable
element. Human approval `confirmo`, 2026-10-07, is in final record
`lab/history/construction/records/00_nucleo/materialization/table-origens-d08b3c2-2026-10-07.md`;
its nested contract.md is the preapproval candidate. Source creates no new
locatable occurrence, only body classification aligned with extraction.
Preserve exclusive/static L1 ownership without I/O/new signature/trait/flag or
eval↔layout phase change. C2/C/macro collections/tests/builds/lineage remain
required before certification.

## Exclusive classification contract

Preserve pure deterministic stateless
`pub fn is_locatable(content: &Content) -> bool` over closed Content, without a
wildcard. Classify the current node, not descendants. New variants require an
explicit decision; new locatable producers require extraction/traversal review.
Layout/introspection share this classification for causal allocation; allocation
and traversal remain in their own modules.

Native true branches: Strong/Emph/Heading/Figure/Cite/Metadata/State/StateUpdate/
StateDisplay/CounterDisplayCallback/ContextBlock/Outline/OutlineEntry/Bibliography/
Equation/CounterUpdate/Table/Footnote. Dynamic is true only with existing
dyn_element_kind(). Remaining variants are false, including Styled/Label/
Sequence/Columns/text/spacing/flow sentinels/math carriers/FigureCaption/
FootnoteEntry. False does not discard a wrapper's locatable descendants.
Strong/Emph remain own occurrences for empty/repeated bodies, surrounding Styled
false. Footnote is true regardless of column layout. SpaceFromNewline stays false
without origin normalization; no old show flag or arbitrary wrapper invents
Heading identity.

Located is locatable iff its body is; Source classifies only its body without
creating an occurrence. ShowRecipe/Realized are transport without own payload.
The current extractor is nominal and Source-normalized; OutlineEntry is now a
native delegated producer. Its earlier true/None discrepancy is superseded, not
an unresolved competing rule. The intended ordinary-domain relation
is_locatable(c)==extract_payload(c).is_some() supports synchronized allocation,
not independent occurrence counting. Dynamic depends on its existing boundary;
claim no universally verified coverage. This consumer's complete executable
match/signature/classification stay unchanged; only its alignment description
changes. Cover native true and representative false cases, own Strong/Emph,
both Space variants and ordinary producer alignment.

## Acceptance and limits

Source controls cover producer/nonproducer wrappers, Located/Source, no duplicate
collection, fallbacks/predicates. Confirm transparency RED before implementation;
existing preservation/single_evaluation_ controls pass before/after. Real workspace
copies with separate Value/Content sentinels retain evidence of absent E0004
barriers before and require E0004 at six selected points after, with sources/
other errors recorded. Restricted resealing only. Validate build/full workspace,
all-targets Clippy warnings/unfulfilled expectations as errors, fmt, strict
Rustdoc, V1/V5/V15/V26/reverse and SARIF removing only selected V16, allowing only
prescribed equivalent V19. Uniform groups share bodies without duplication/
suppression; structural barriers are not proof of execution of every alternative
or a defect in every fallback.

For OutlineEntry, L0 first and local tests/real functional RED before code.
Preserve old controls/CLI measurement; repeat direct/synthesized/mixed body()/field
fixtures at language level. Separate copied Content sentinel must add E0004 at
W1–W6 after, not before, without other errors/stubs. Keep logs/inputs. Reseal only
five affected pairs after valid V15/V26. Require workspace build/fmt/all-targets
Clippy -D warnings/-D unfulfilled_lint_expectations, Rustdoc -D warnings, full
workspace suite, strict/reverse lineage, diff and differential SARIF: six V16
removed (239→233), six new informational V19; extractor complement loses one
alternative and two needs_fresh_index groups move OutlineEntry false→true.
No new V20 or other diagnostic change after line mapping. V19 counts alternatives,
not execution coverage. No suppression/global configuration change. Under
12 GiB/zero swap/one job, heavy commands sequentially; record state/UTC/hashes.
ADR-0127 internal parity flow adds no API/field/trait/default/phase/compatibility.
No publication/commit/push. Other V16/general objectives remain open.


## Approved Figure/Grid occurrence amendment (2026-10-19)

### Evidence before specification

Baseline `731f0ffdf4c7c152f590551e72ff63f7bd85ef85` preserves the measured proposal in `lab/results/v16-corrections-2026-10-19/figure-kind/review.md`, its `agents/contracts/design.md`, semantic partition, independent audit and counter receipts. The fixed oracle is commit `bd5ebec285505889e8ff1d4f68804ab147a699f3`, tree `cac836c07e4dec2a89219370428292393a3216b5`. Constructor string kind loses function identity; constructor inference precedes occurrence styles; separated Grid fields lose source order. Typed identity, lexical presence, field traversal and counter results are language semantics/morphology. The chosen Rust carriers are implementation mechanics. The owner explicitly approved the linked public fields, contracts, phases and compatibility changes on 2026-10-19 under ADR-0127; this amendment materializes that bounded decision.

### Exclusive contract

Figure remains locatable, with every existing pure locatability branch unchanged. Audit any fixture kind intent: old string adapter means custom Name, actual table/image requires typed Element. Preserve occurrence/locatability assertions.

### Acceptance and limits

Preserve all unrelated prior obligations and nucleus pins. This amendment supersedes only conflicting Figure/Grid clauses stated above. Require independent semantic RED→GREEN, exhaustive decision extension builds, existing workspace/build/tests/all-targets/Clippy/Rustdoc/fmt, canonical paths, strict forward/reverse lineage and valid V15/V26 before scoped resealing. No suppression, severity downgrade, weakened assertion or global hash repair. The bounded package does not certify full Figure/Grid parity: standalone HTML rendering, complete caption synthesis, supplement-dependent selector preview, external Dynamic enumeration, Grid footer phase and complex Table supplemental target order remain visible debt.


## Approved reference contribution integration

Measured existing boundary before decision: `01_core/src/compiler/introspect/locatable.rs:22 and :58` retains the old generic transport or legacy assertion behavior. Source inspection establishes ownership; the independently frozen actual L3 INNER_PREPARATION RED establishes the language omission.

The human approved frozen proposal SHA1578cbea7378b739a7c1b0809d3437c0165c2de6d288e40b2db75c9ce7e38ff2, recorded in `lab/results/v16-corrections-2026-10-19/figure-kind-implementation/reference-phase-approval.json`, including the separate no-child clarification. Actual L3 explicit/callback INNER_PREPARATION regressions failed on the unchanged pre-implementation source (`reference-phase-red-frozen`), authorizing RED-to-GREEN for this exact phase. Existing unrelated obligations remain.

The approved generated reference ContextBlock is execution transport, not a semantic Context source element: classify it false through the exact L1 producer classifier. Ordinary ContextBlock remains true. Its real Location is carried explicitly and registered by the owning walker, never synthesized from hashes or semantic payloads.

No additional public contract beyond the exact three approved transport functions, new target inference, second arena, shared result/effect cache, fake observation, weakened diagnostic or unrelated generic visitor change is authorized. Preserve five-attempt stabilization, canonical paths and scoped lineage; validate reached and hidden effects, forward/repeated references, aliases, missing/unnumbered/non-Figure/bibliography/page controls and mixed target behavior.

## Approved batch E integration

Measurement: pre-E inputs and bilateral reflection in
`lab/results/symbol-identity-2026-10-23/{baseline.json,before/receipt.json,additional/receipt.json}`.
The owner approved the native Symbol declaration on 2026-10-23.
Apply the pinned Symbol claims in this consumer’s existing exhaustive projections and match arms.
Preserve the existing unit responsibility and all other variants/effects; no public contract beyond the approved Content addition or phase move.

## Locatable elements parity (2026-12-04)

### Measurement

Provenance: HEAD `9ff0a21ec`, release binary built from that state
(`/dev/shm/typst-l3a`); vanilla oracle pinned by `lab/parity/vanilla.json`.
Probe `/dev/shm/qp/q.typ` (one of each element), `typst query q.typ <sel>`,
JSON array length:

| selector | vanilla | crystalline |
|---|---|---|
| title | 1 | 0 |
| par | 3 | 0 |
| strong | 2 (one is the term of a terms item) | 1 |
| link, underline, overline, strike, highlight, raw | 1 each | 0 each |
| list, enum, quote, figure.caption, ref, footnote.entry | 1 each | 0 each |
| terms | 1 | error "terms is not locatable" |
| divider | 1 | error "divider is not locatable" |

Already equal: heading, emph, figure, footnote, math.equation, metadata,
outline, outline.entry, table, document, image (the probe has no image).
`typst eval 'query(list).len()' --in q.typ` shows the same gap, so the cause
is in L1 introspection, not in the CLI.

### Evidence

- The pinned vanilla lists every locatable element in
  `lab/typst-original/crates/typst-library/src/introspection/location.rs:26-52`.
  An extra probe adds `image` (vanilla 2, crystalline 0) and `pdf.attach`
  (vanilla 1, crystalline 0). `asset` and `document` exist only in the bundle
  target and stay outside this paged package.
- At HEAD, `01_core/src/compiler/introspect/locatable.rs:137-247` classifies
  Raw, Link, Ref, Image, Styled, Divider, Terms, Quote, the decorations,
  Title, PdfAttach, FigureCaption and FootnoteEntry as not locatable;
  `extract_payload.rs` returns `None` for the same set.
- List and enum items are grouped before introspection: for the paged target
  `01_core/src/compiler/eval/mod.rs:947` calls `realize/lists.rs:204`
  (`group`), which forms one `Content::Terms` per run with `ListKind`
  List/Enum/Terms (`lists.rs:74`). `selector_matching.rs:388` already maps
  each kind to `list`/`enum`/`terms`. A query therefore sees one grouped
  element with its `children`.
- `highlight` has no own variant: it is a `Styled` origin carrying
  `Style::Highlight`, the criterion `show highlight` already uses
  (`selector_matching.rs:212`).
- Vanilla realizes three occurrences from a host: the term of a terms item as
  `strong` (`typst-layout/src/rules.rs:180`), the figure caption as a
  `FigureCaption` field (`typst-library/src/model/figure.rs:205`) and one
  `FootnoteEntry` per note (`typst-layout/src/flow/compose.rs:819`).
  Crystalline has no node for any of them in the content tree.
- Locations are a sequential `Locator` stream shared by the walk and the
  layout (`layout/mod.rs:1323`); an occurrence the layout does not visit
  would shift every later Location. The planned page-running construction
  (`introspect/page_running.rs:1874`) builds its own introspector.
- The "not locatable" errors come from
  `eval/bindings/value_methods/element_where.rs:187-190` (`divider`, the
  first `terms` row, which shadows the second at `:378`).
- Paragraphs: vanilla forms `par` in realization
  (`typst-realize/src/lib.rs:1206-1218`) from inline runs between block
  elements. Crystalline forms `Content::Par` only when a `par` show rule
  exists (`eval/rules/apply.rs:120`, `realize.rs:24`), by parbreak, and its
  layout keeps paragraph formation.

### Decided behavior

- Locatable by classification (`is_locatable` true, `extract_payload` =
  `NativeElement`): Title, Raw, Link, Ref (normal form), Image, PdfAttach, Divider, Terms
  (list/enum/terms groups), Quote, Underline, Strike, Overline, and a
  `Styled` whose styles carry a highlight. The exhaustive matches stay and the
  invariant `is_locatable(c) == extract_payload(c).is_some()` holds.
- Derived occurrences (term `strong`, `figure.caption`, `footnote.entry`) are
  recorded by the walk and the planned construction at their vanilla point of
  document order, with Locations in a band from `1 << 63` that no `Locator`
  step uses; they share the sealed position of their host. They have no node of
  their own; FigureCaption and FootnoteEntry keep their `false`
  classification.
- This supersedes the "Remaining variants are false" clause of the
  exclusive classification contract only for the variants named above and
  for a highlight Styled origin; every other Styled stays false.
- `par` is left out: matching vanilla needs paragraph formation before
  introspection, which today belongs to layout. That is a pipeline phase
  change and needs a separate decision.

Tests in this owner (`locatable.rs`, `locatable_elements_parity_tests`):
classification of the new variants, query counts of the probe without its
outline, fields (`link.dest`, `ref.target`, `raw.text`, `list.children`,
`footnote.entry.note`, `figure.caption.body`), `func` identity and the
vanilla order of a union, list/enum/terms grouping (tight, wide, nested,
interrupted, in a block), and `Selector::Location` for each occurrence.
They failed on HEAD (6 failures) and pass after the change.

Later evidence in this package:

- A page reference (`ref(.., form: "page")`) under a page-running pass with
  a numbering function rendered `?` instead of `R1` once Ref was locatable
  (`p1159_referencia_usa_vista_unaria_com_footer_explicito`). Only the
  normal form is locatable here; page references stay outside the package.
- An element that became locatable here and sits directly in math content
  is laid out by the math layouter's own Layouter, which takes no step of
  the shared stream; emitting it shifted later Locations. The walk and the
  planned construction do not emit those occurrences (`laid_out_by_math`).
  Locatable elements inside equations therefore stay outside the package.
- Derived Locations are a function of the host Location and a slot
  (caption 0, entry 1, term item `2 + i`), so the pure, planned and runtime
  introspections agree on element keys.

Approved on 2026-12-04 (“Sim, corrija”): vanilla-parity correction of locatable elements.

## Labelled element locatability parity (2026-12-08)

**Measurement.** Vanilla gives a location to every element that is locatable, labelled or already located when realization first prepares it, and emits its start and end tags (`lab/typst-original/crates/typst-realize/src/lib.rs:546–556`, `prepare`, `TagFlags { introspectable: elem.is_locatable() || elem.label().is_some() || ... }`); the introspector indexes those tags, so `query`, `locate`, `counter(<label>)` and `link(<label>)` see a labelled block, box, text or symbol. At base `4d4a2d50d` a label whose target has no occurrence of its own was not registered at all: `is_locatable` classifies `Label` and its non-locatable targets as false (`01_core/src/compiler/introspect/locatable.rs:22`), the walk only propagated the label to a locatable descendant or recorded it as unreferenceable (`01_core/src/compiler/introspect/labelled.rs:246–420`), and the layout advanced the location stream only for locatable content (`01_core/src/compiler/layout/mod.rs:1329`). Measured with the standard preamble: `symbols/symbol.typ` `issue-5930-symbol-label` failed with `array is empty`, `model/par.typ` `issue-4770-par-tag-at-start` with `Assertion failed: 0 != 1`, `introspection/locate.typ` `locate-migrated-breakable` with `type none has no method position`, `model/link.typ` `link-to-label-duplicate` compiled where vanilla reports ``label `<hey>` occurs multiple times in the document``, and `introspection/counter.typ` `counter-label` displayed `0`/`0` where vanilla displays `1`/`2`. Probe `#emoji.face<lab>` with `query(<lab>).first()`: vanilla `func()` is `symbol`, `fields()` is `(text: "😀", label: <lab>)` and `.text` is `"😀"`; `@b` to `#block[B]<b>` reports `cannot reference block` in vanilla and `label <b> does not exist` at base. Classification: which elements are introspectable and what a query returns are language semantics; the location is allocated in the same realization/introspection step that already allocates locatable occurrences, so no pipeline phase changes.

**Decided behavior.** `label_owns_location` (this file) is true for a `Label` whose target reaches no occurrence of its own through the carriers along which the walk propagates a label (Source, ShowRecipe, Styled, Par, PdfArtifact, PageRun, HtmlFrame, ListItem, EnumItem); a Located or Realized target, a nested Label, a Ref, a locatable target and an empty or space target keep their existing paths. Such a label is an occurrence of the labelled element: realization locates it when it finishes occurrences (`compiler/realize/mod.md`), otherwise the walk and the layout take the same next step of the location stream (`compiler/introspect/walk.md`, `compiler/layout/mod.md`), and the page-running plan assigns and replays it like a payload-owning root (`compiler/introspect/page_running.md`). The walk emits a `NativeElement` start/end pair carrying the label, registers the label at that location, stores the labelled content as the queried element and records an automatic counter step, so `counter(<label>)` counts it; the label stays unreferenceable with its existing classification (`compiler/introspect/labelled.md`). A located labelled element exposes the label and its element's fields to field access (`compiler/eval/bindings/field_access/fields.md`). `is_locatable` itself is unchanged: `Label` and the target variants stay false, so no other occurrence and no layout of any element changes. Inside math the label keeps its earlier path (`laid_out_by_math`).

What must hold: labels never change layout or rendering; locatable targets keep their single occurrence with the label; `ref`/`@label` to a non-referenceable target keeps an error (`cannot reference text`, or the raw/equation messages); duplicate labels are reported by `link` and `ref` as in vanilla. RED-first tests: `labels_on_nonlocatable_targets_own_a_location`, `labelled_nonlocatable_elements_are_queryable_and_stay_unreferenceable`, `located_labelled_content_exposes_its_label_and_its_element_fields`. The sentence of “Native true branches” “Remaining variants are false, including Styled/Label/…” still holds for `is_locatable`; a Label that owns its location is classified by `label_owns_location`, not by `is_locatable`.

**Package results.** Verified with the standard preamble on the final release binary: `issue-5930-symbol-label` and `issue-4770-par-tag-at-start` now compile; `link-to-label-duplicate` now reports vanilla's ``label `<hey>` occurs multiple times in the document``. `counter-label` now counts its labelled boxes but displays `2`/`2` where vanilla displays `1`/`2`, because its `count` is one `context` value reused through `let`, which reads a single location for every use (the base binary shows the same single location for `#let count = context here().position()` used twice); with a separate `context` per use the same document displays `1` and `2` as vanilla. Measured residuals: `locate-migrated-breakable` now fails with `Assertion failed: (page: 1, x: 19.45pt, y: 16.58pt) != (page: 2, x: 10pt, y: 10pt)` — the position of a block-level occurrence that follows inline text is captured in the preceding line, which the base binary also does for a labelled `figure` in the same document; `ref` to a labelled block or box reports `cannot reference text` where vanilla names the element (`cannot reference block`, `cannot reference box`), which needs a new message key; `repr` of a labelled element prints `label("…")` (the existing repr of `Content::Label`, `compiler/eval/repr/content.rs:524`) where vanilla prints the element; a show rule that replaces a labelled non-locatable element (`#show <t>: it => [[#it]]`) still leaves no queryable occurrence; `locate` of a missing or duplicate label returns `none` instead of vanilla's errors (unchanged).

Provenance: base commit `4d4a2d50d50f7dcf461d3ff114fd7b3769b3c06c` (clean tree), release product binary SHA-256 `fcf841da71195de1ff14669cd3a66d84a0393ef6780ece40447d1d533a919750`; after: uncommitted working tree of this package (files listed by `git diff HEAD --stat`), release binary built from this sealed tree (its SHA-256 is recorded in the package report); pinned vanilla `a6dcd82927b2a44bb089bc9151e29566e84e7d5a`, SHA-256 `e36333ee02be2066646ad632996d92468af9a60b834c6e518ce00ccf3221bb3b`. Every section of `lab/typst-original/tests/suite/**/*.typ` ran with the standard preamble from a scratch directory under `lab/typst-original/tests`, removed afterwards.

Approved on 2026-12-08 (“Sim, continuar”): vanilla-parity correction of labelled element introspection without a pipeline phase change.

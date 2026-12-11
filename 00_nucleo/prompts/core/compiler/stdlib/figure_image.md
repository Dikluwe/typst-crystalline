# Prompt L0 — `stdlib/figure_image` — imagens
Hash do Código: 8ae17a02

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/caption-projection.toml sha256:b57c37587932a65caedce0b0df5691463ad336b90126a978ea88a7c369432738
- 00_nucleo/prompts/_nuclei/content/symbol-identity.toml sha256:5060f0989415e92d54eab2a82afd84ba11472aef635d15830f9fb6ee3469aea9
- 00_nucleo/prompts/_nuclei/figure-placement.toml sha256:86797e01ffab87b98e601e7530074daec3a66252c8dd93eb918af8e775b1b8d0
- 00_nucleo/prompts/_nuclei/image-source-provenance.toml sha256:19a4e9d6333f8000f9f64a3520c15a82f052dca270a845a38c727e630a512b5e
- 00_nucleo/prompts/_nuclei/svg-preparation.toml sha256:fe0ab743c1021c51893406cde3ae40925535e1739888ef9b8287f66edfdaf896

**Layer:** L1
**Exclusive consumer:** `01_core/src/compiler/stdlib/figure_image.rs`

## Evidence before specification

Image and existing native_figure share this exclusive consumer; a historical missing-dedicated-Figure-spec drift note does not excuse omission of its complete current clauses below. Shared stdlib conventions remain `00_nucleo/prompts/core/compiler/stdlib/mod.md`. Historical probes against `9f2b6e8715237cb086899a42873660fe744622e8` retain their original snapshot limits and do not certify later pins. The October reference was `bd5ebec285505889e8ff1d4f68804ab147a699f3`. Read `lab/parity/vanilla.json` for new comparisons. Language semantics, syntax, morphology and observable diagnostics govern acceptance; enum/match/algorithm structure is mechanics. Source inspection is not inferred upstream intent.

Image format/payload/source-page probes distinguish SVG/PDF sources deliberately unsupported, signature validation in eval versus deep decode in L3 and detached decode diagnostics. The old claim Args lacks individual origins is historical, superseded by later causal occurrence transport; this source's remaining detached paths remain debts, not permission to remove new origins. `lab/history/construction/records/00_nucleo/materialization/typst-passo-1141.md:4` explicitly confirms Path|Str gate 2026-08-24; pinned foundations/path 15-29,62-81 grounds sandboxed read_path rather than old str-only read_bytes.

Caption 2026-09-21/586e1bd43fae probes and pinned figure 511-591 distinguish Align top/bottom from wrongly specified Str, omission/explicit fields and unsynthesized values. Human approval after causal 3ac60a578 covers reduced qualified constructor/entity plus Figure caption cast; integration corrected both implementation/two tests after direct oracle refuted shared bad L0 position-string assumption. Historical core 6129 pass is that bounded snapshot, not universal synthesis proof. Image alt human-confirmed 2026-09-23, fixture SHA `90475d9f6bd2b6964495861203c480af064b7273c14dc0feb492f79444dbd7d4`, PDF/UA106/0,623/0 and pinned image 165-181 distinguish missing alt field/type versus rendering.

tekt-v16-figure-casts-2026-10-17/before/before-expanded-measurement preserves dirty HEAD 06848cdcb5450f2c555626bf116bc7acd82bd82b/UTC/stat/source/L0/config/binaries/130 pairs. Silent Figure body Empty/caption-type-name/kind-inference fallbacks differ; pinned body→caption→kind validation wins over named order. type-kind-probe/more-cast-probe/type-kind-classes measures 38Types(37CLI+Location source), pinned value 647-658/element 210-214/symbol 133-137/math accent 189-214/lr 144-198: callable Type/Symbol is not necessarily Element. Symbol Content carrier gap is real SY1 debt. caption-shape-expanded-before separates observed source from actual binary build source for 7new+8prior cases; None/Str/Symbol coercions already fit existing Content entity, while explicit separator Auto presence doesn't. V17 T241/T242 at 174/177 has source/L0/AST/CI28guards 21owners evidence, no runtime/AI-benefit claim.

## Exclusive current image contract

native_image(path,width?,height?,fit?,page?,alt?) reads only through injected World abstraction, no direct filesystem/global state. File source Value::Path|Str (approved PNG Bytes branch is specified below): rooted helper resolves Str once in caller context, preserves resolved Path, reads World::read_path. Use normalized vpath for extension/loaded bytes for signature, preserve portable virtual identity only, never physical PathBuf/sandbox bypass. Keep dimensions/fit default cover with contain|cover|stretch.

page optional positive Int is validated no-op while PDF source unsupported;0/negative exact `number must be positive`, wrong `expected integer, found {tipo}`. alt optional Str→Option<EcoString>, absent remains observable for later PDF/UA-specific validation, never paint/text/size/fit/MIME/read behavior; other targets unchanged. Entity public-field gate was separately confirmed, no arbitrary new metadata.

After loading reject case-insensitive svg/svgz exact `SVG images are not supported yet`, pdf `PDF images are not supported yet`, regardless signature. Unknown detector→`unknown image format`. PNG/JPEG/GIF/WebP known signature proceeds without full eval decode; L3 validate_document_images before export performs deep validation and fails `failed to decode image ({detalhe})`, detached existing nuance rather than silent omission. Dedicated format detector/entity owner shared with exporter. PDF-source/hayro/Form-XObject/other decode dependencies are consciously scoped out, no new L1 heavy/I/O logic here. Existing detached argument/file errors remain independently inventoried, not complete causal-span parity.

## Exclusive current Figure and caption contract

native_figure body accepts Content/LocatedContent/Str/None(Empty)/Symbol(graphemeText provisional), missing exact `missing argument: body`, unsupported `expected content, found {vanilla_type_name}`. Caption None means absence, Content/LocatedContent/Str/Symbol supported, invalid `expected content or none, found {tipo}`; FigureCaption body extraction retained. Kind Str keeps name/Auto keeps historical auto; Func only existing native_element_fields or Func::element_name recognized Element, no name comparison/constructor execution. Arbitrary Func/With→`expected element`, other invalid including None→`expected function, string, or auto, found {tipo}`. Valid Element Func still takes historical inference path pending typed-kind public evolution; no false equivalence to String kind. infer_kind_from_body V16/recursion/phase remains open, no fabricated neutral-container leaves to silence lint.

Type kind with constructor→`expected element`, no constructor→`type {nome longo} does not have a constructor`; exhaustive measured Type classification, Bool name boolean/Relative name relative length. Callable accent/LR Symbol→`expected element`, noncallable→`symbol {valor} is not callable`; delegate accent/LR classification private bridges, no copied tables/new public Func/trait. Symbol body/caption preserves whole graphemeText as current markup, not Empty/error and not complete SymbolElem morphology/reflection (SY1).

Validate body→caption→kind once, preserve Args/occurrences/extras/unknown-name order. Type errors use first body/last caption-kind corresponding value_span, then occurrence.span then args.span, never Value equality/string search. Missing keeps detached existing policy for caller origin. Shared private figure_argument_value_span extracted from already-tested closure serves Figure/caption without reevaluation or unrelated order changes.

native_figure_caption(body,position:,separator:) creates existing Content::FigureCaption(FigureCaptionElem{position,separator,body}). Body/Separator pure cast Content/LocatedContent/Str/None/Symbol; None→known Empty including explicit separator:none, Symbol→provisional Text. Required body/named-body/extra/type diagnostics measured: `missing argument: body`, `expected content, found {tipo}`, ``the argument `body` is positional`` with inherited measured hint. Position only Align2D{h:None,v:Some(Top|Bottom)}, no horizontal component/String; preserve exact ``expected `top` or `bottom`, found left``/`expected alignment, found string` and invalid-alignment repr. Position/Separator omitted remains None/unset, don't materialize defaults. Field order explicit position,separator,body; declared presence preserved in original value. Figure currently extracts only caption.body; stored position/separator have no visual effect.

Do not synthesize kind/supplement/numbering/counter/figure_location, realize numbering/supplement text, resolve locale default separator, or apply explicit caption position/separator visually in this reduced slice. Unsynthesized getter errors differ upstream, not language parity claimed from missing fields. SeparatorAuto versus omission cannot fit Option<Content>; FG1 proposal required before sentinel/public change. Typed-kind/synthesis/recursion FG1 and SymbolElem/reflection SY1 remain follow-ups at tekt-v16-figure-casts-2026-10-17/follow-ups.md, not executable authority.

## Acceptance and limits

Preserve image loading/format/signature/deep decode errors/page validated-no-op/alt presence/type/source sandbox controls and existing geometry. Figure functional RED before code for missing-invalid body/caption/kind/causal precedence/extra order, actual aliases/homonyms/Type/Symbol cases and grapheme survival; repeat 130 pairs classifying intended fixes/controls/prior diagnostics without claiming JSON/fields/reflection completeness. Caption Align top-bottom versus String/left, None/Str/Symbol/Located coercions/known EmptySeparator/span,7new+8prior controls and exact independent RED→GREEN. Source/public carrier graph audited before proposals; no defaults/synthesis invented at encoding or construction.

V17 structural rewrite preserves accepted domain/error/short-circuit/effects with no suppression/config hiding; existing functional controls before/after, family RED→zeroV17. L0/validV15-V26 before restricted owners reseal/full workspace/build/strict all-target Clippy+unfulfilled/Rustdoc four indexes/fmt/strict-reverse lineage/diff/SARIF, sequential 12GiB/High 10GiB/swap 0/jobs1, no release/merge/commit/push; RG1 independent. No general ICC/morphology/render/phase certification or new public default/signature from this internal repair.


## Approved Figure/Grid occurrence amendment (2026-10-19)

### Evidence before specification

Baseline `731f0ffdf4c7c152f590551e72ff63f7bd85ef85` preserves the measured proposal in `lab/results/v16-corrections-2026-10-19/figure-kind/review.md`, its `agents/contracts/design.md`, semantic partition, independent audit and counter receipts. The fixed oracle is commit `bd5ebec285505889e8ff1d4f68804ab147a699f3`, tree `cac836c07e4dec2a89219370428292393a3216b5`. Constructor string kind loses function identity; constructor inference precedes occurrence styles; separated Grid fields lose source order. Typed identity, lexical presence, field traversal and counter results are language semantics/morphology. The chosen Rust carriers are implementation mechanics. The owner explicitly approved the linked public fields, contracts, phases and compatibility changes on 2026-10-19 under ADR-0127; this amendment materializes that bounded decision.

### Exclusive contract

Stop constructor-time infer_kind_from_body entirely. Native Figure validates body→caption→kind→supplement→numbering→unknown/excess arguments, independent of named source order. Preserve last named value_span→occurrence.span→Args.span and positional origins. Kind omission is None, explicit auto Some(None), string Some(Some(Name)), and actual recognized element Func Some(Some(Element)) retaining the original Func identity. Use typed native_element_fields registry or actual FuncRepr::Element, never name alone; preserve Type/Symbol/With errors. No inference/callback executes during construction.

Supplement accepts Auto, None, Content, LocatedContent, Str/Symbol via Content cast, and Func with its argument span. Invalid supplement errors `expected content, function, none, or auto, found {type}`. Numbering accepts Str/Func/None, transports the exact supplied Value in existing figure.numbering Styled chain; omission stays absent. Invalid numbering errors `expected string, function, or none, found {type}`. Explicit constructor values override inherited settings; resolved fields start None. Preserve body/caption cast semantics, unknown/excess diagnostics, all independent figure.caption and image loading/decoding contracts including unsupported SVG/PDF. New kind inference/preparation belongs to the occurrence coordinator, not this owner.

### Acceptance and limits

Preserve all unrelated prior obligations and nucleus pins. This amendment supersedes only conflicting Figure/Grid clauses stated above. Require independent semantic RED→GREEN, exhaustive decision extension builds, existing workspace/build/tests/all-targets/Clippy/Rustdoc/fmt, canonical paths, strict forward/reverse lineage and valid V15/V26 before scoped resealing. No suppression, severity downgrade, weakened assertion or global hash repair. The bounded package does not certify full Figure/Grid parity: standalone HTML rendering, complete caption synthesis, supplement-dependent selector preview, external Dynamic enumeration, Grid footer phase and complex Table supplemental target order remain visible debt.

## Located supplement alias preservation

Actual `reference-matrix-product-2-main/receipt.json`, case
prepared-alias-two-references, records queried Figure/count/distinct-Location
values [[4,[3],[1],4]] while the pinned oracle reference-acceptance/oracle receipt
records [[2,[1],[1],2]]. The constructor's supplement cast calls
caption_content_value at figure_image.rs:39, where LocatedContent(snapshot,actual
Location) was projected to snapshot.content() alone. That erases an intentionally
prepared alias before two reference uses; source parent/derived re-location then
creates extra automatic actions. This is a measured alias-contract defect, not
permission to deduplicate by value, regenerate a Location, or skip counter actions.

For LocatedContent accepted by this existing content cast, retain its existing
content unchanged inside the existing Content::Located carrier with the supplied
actual Location. Figure query snapshots already contain the prepared Figure
entity fields (their separate authoritative fields slot is None in this measured
path). Preserve that complete underlying entity, source wrappers and resolved
kind/supplement state; do not invent a generic snapshot-field reification API or
fabricate extra fields. Other Value casts and native_figure's separate body and
caption branches remain unchanged. Existing figure.caption helper callers retain
the same content and identity instead of losing an accepted Located alias.

Add a focused native Figure constructor control using a fully prepared Figure
LocatedContent as its supplement: require the exact original Location and complete
body/caption/kind/lexical/resolved fields, without executing any callback. The real
repeated-reference matrix remains the language-level RED→GREEN requirement. This
is an internal correction within the approved alias/carrier contract, with no new
public signature, entity field, phase, inference or generic Func/Content equality.

## Approved batch E integration

Measurement: pre-E inputs and bilateral reflection in
`lab/results/symbol-identity-2026-10-23/{baseline.json,before/receipt.json,additional/receipt.json}`.
The owner approved the native Symbol declaration on 2026-10-23.
Preserve the selected raw Symbol as Content::Symbol when casting a content argument; preserve quoted/numeric/manual legacy carriers and argument diagnostics. Matrix comma syntax recognizes the native Symbol comma without altering the payload.
Preserve the existing unit responsibility and all other variants/effects; no public contract beyond the approved Content addition or phase move.


## Approved issue8890 Figure placement — 2026-10-31

### Measurement before decision

`lab/results/construction/diagnostics/issue-8890-2026-10-31/{analysis.json,svg-geometry.json,report.md}` preserves the exact HEAD3c6b0ce7, UTC, clean/dirty state, pinned vanilla64c5e8c0 executable/source/inputs and PDF/SVG measurements. Original Figure placement is rejected in Tekt at stdlib/figure_image.rs:342-360; vanilla loses D after deferring the float. The supported Place control preserves A–E but puts its float on page3 after continuation text, so it does not certify the original trigger. Current source/owner bytes and concurrent dirty state before this amendment are preserved under `lab/results/construction/diagnostics/issue-8890-placement-2026-10-31/before/` and before.json. Geometry/presence/positions are language; queue/carrier mechanics need not copy vanilla.

The user explicitly approved the concrete public-contract proposal with “Aprovo” in this chat; approval.json binds its exact scope. This satisfies ADR-0127 for FigurePlacement and the two public fields only, with existing layout phase/default in-flow behavior retained. The prior placement scope-out is superseded only for this approved subset.

### Exclusive responsibility

Validate named placement with the existing source value span after current Figure arguments and before excess validation. Accept none/auto/pure vertical top/bottom Align; reject horizontal/horizon and other values without coercion. Store typed lexical placement, resolved absent. Omission retains the current in-flow default. Preserve kind/supplement/numbering order/effects and all image behavior.

### Gates and limits

L0 and scoped reseal precede real RED, code and GREEN; valid V15/V26 precede repairs. Preserve all other ownership, previous clauses/ratifications and concurrent changes. Use only /dev/shm/typst-crystalline-8890-materialization-target for this amendment's compilation/test temporaries, one job, 12GiB virtual ceiling and zero swap. This target supersedes older task-specific target paths only for the present amendment. Record state/hash/UTC around every measurement. Revalidate original and link PDF/SVG, controls and finite progress with all A–E once; page count itself is not an oracle for a known vanilla defect. No new phase/default/compatibility change beyond the approved fields. Do not suppress lint, weaken tests, copy upstream defects, commit or claim global qualification from scoped checks.


## Approved PNG byte source — first raster subset

Evidence: `lab/results/construction/diagnostics/image-input-scope-2026-10-31/`
contains bilateral source/format/reflection/render probes before this decision.
`lab/results/construction/diagnostics/png-bytes-2026-10-31/approval.json` binds
the explicit human approval and exact public proposal. ADR-0127 public/compatibility
gate is satisfied only for path:Option<String>, source:Option<Value> and PNG bytes
with original source. Raster phases, defaults and public constructor signatures
remain. SVG/PDF and format/raw pixels stay pending. JPEG/GIF/WebP byte admission and the measured WebP decode correction are completed by the subsequent explicit user request below.
The partial constructor is incomplete: temporary task admissao-png-bytes owns this
subset; admissao-demais-raster-bytes and cor-webp-pdf complete the named remaining
raster subsets. No claim of full image parity or #8996 closure.

Own recognized JPEG/PNG/GIF/WebP Bytes admission without any World resolve/read call, path None, payload copied into the existing Arc and original source captured. Existing Path/Str keeps Some(normalized vpath), rooted loading and original value. Named arguments and legacy raster format behavior stay; reject empty/unknown bytes with unknown image format. Continue SVG/PDF exclusions. Do not inspect SVG or change format precedence. Native construction attaches the captured source to the approved entity; the unchanged Content::image adapter remains for legacy internal callers. No fake path is created for bytes.

The invalid source type diagnostic includes admitted Bytes: exact measured
`expected path, string, or bytes, found {vanilla_type_name}` from the preceding
image-input-scope matrix invalid-type case. No change in named-argument order.


## JPEG, GIF and WebP byte admission — completion

Evidence and explicit user request: `lab/results/construction/diagnostics/raster-bytes-2026-10-31/`.
The original ImageElem schema gate remains ratified. This extension adds no public
field, signature, trait, default, phase or compatibility change. ADR-0127 continuous
flow covers raster admission and the measured internal WebP color correction.
PNG behavior and source invariants remain; SVG/PDF and format/raw pixels stay out.

Extend the existing admitted byte raster set to JPEG/PNG/GIF/WebP while preserving the ratified optional path and original source semantics. The previous temporary pending subset admissao-demais-raster-bytes is completed here; original source contract and legacy absence remain. No new public schema, phase, flag or vector support.

Update the current native image source documentation to describe raster bytes
versus rooted files and real ImageSizer layout, replacing historical placeholder
claims without changing behavior.


## Approved SVG/SVGZ extension — 2026-11-01

Human ADR-0127 approval: `lab/results/construction/diagnostics/svg-svgz-2026-11-01/approval.json`. Exact contract and phase: `lab/results/construction/diagnostics/svg-image-gate-2026-10-31/proposal.md`. This scoped extension supersedes earlier SVG scope-out/prohibitions only for this feature; preserve unrelated contracts.

Supersede only the previous SVG/SVGZ rejection and scope-out. Admit file and byte SVG candidates while preserving original Value::Path/Str/Bytes, original raw payload, selected format, resolved RootedPath for files and caller FileId for bytes, plus source span. Loading SVG bytes must not read an image file. Referenced SVG resources may subsequently be acquired only through injected World in L3. Do not prepare fonts, XML, gzip or render in eval. Keep public native_image signature, existing raster behavior and PDF scope-out.


## Approved SVG/SVGZ materialization — 2026-11-01

Human approval: `lab/results/construction/diagnostics/svg-svgz-2026-11-01/approval.json`. Preserve unrelated contracts.

Apply the approved SVG extension while preserving original source and existing raster behavior.


## Approved SVG/SVGZ materialization — 2026-11-01

Human approval: `lab/results/construction/diagnostics/svg-svgz-2026-11-01/approval.json`. Preserve unrelated contracts.

Transport the approved selected image format and SVG provenance through existing constructors/clones without changing raster behavior or inventing source. Legacy literals use explicit absence; reconstruction preserves the existing format.


## Approved SVG/SVGZ materialization — 2026-11-01

Human approval: `lab/results/construction/diagnostics/svg-svgz-2026-11-01/approval.json`. Preserve unrelated contracts.

The full-suite RED native_image_formato_desconhecido_gera_erro shows extension-selected raster formats bypassed the existing unknown-signature refusal. Preserve early unknown image format for unrecognized raster payloads even when the path has a recognized raster extension. Explicit SVG/SVGZ extensions still reach SVG validation; retain selected-format authority for recognized signatures and all original-source semantics.

## Layout family package

`figure` accepts `gap` (length) and `outlined` (boolean), carried as the figure's own styles like `numbering`. A caption's own position travels with its body.

Approved on 2026-11-26 (“Aprovo A–E”): `00_nucleo/diagnostics/layout-package-2026-11-26.pt-BR.md`.

## Paths package

File access errors are reported as the world gives them, without an `image()` prefix.

Approved on 2026-11-26 (“Aprovo A–C”): `00_nucleo/diagnostics/paths-package-2026-11-26.pt-BR.md`.

## Diagnostic catalog migration (ADR-0133)

A path read error comes from `read_path_value` as a keyed diagnostic (`ExpectedFound` or `External`); this owner only places it at the call span. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

Batch `batch4`: the errors of `figure`, `figure.caption` and `image` are keyed (`ExpectedFound`, `ExpectedElement`, `TypeHasNoConstructor`, `SymbolNotCallable`, `ExpectedTopBottomFound`, `UnknownImageFormat`, `ImageFormatMismatch`, `PdfImagesUnsupported`, `PositionalNamed`, `MissingArgument`, `UnexpectedNamedArgument`). The test doubles of this owner follow the new `FileError::NotFound(path)` and keyed `World` signatures of ADR-0133; no production message of this owner changed. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Argument and value parity (2026-12-05)

**Measurement.** Vanilla `figure` declares `alt: Option<EcoString>` (`lab/typst-original/crates/typst-library/src/model/figure.rs:152`); `figure(rect(fill: red), alt: "A red rectangle")` compiles (`pdftags/figure.typ:figure-tags-only-marked-content-with-alt`). Crystalline `native_figure` (`01_core/src/compiler/stdlib/figure_image.rs:360-383` at the base) rejected `alt` as an unexpected argument.

**Decided behavior.** `alt` accepts a string or `none` and travels as the figure's own style `figure.alt`, like `gap` and `outlined`; other types report `expected string or none`. RED-first test: `figure_accepts_alt_text`.

Provenance: base commit `28206150d` (clean tree). Each upstream section was compiled with the pinned vanilla `lab/typst-original/target/release/typst` and with the crystalline release binary built from that commit, then from the uncommitted working tree of this package (`/dev/shm/build-pkgC/release/typst`, files listed by `git diff HEAD --stat`); the scratch sections ran from a temporary directory under `lab/typst-original/tests`, removed afterwards.

Approved on 2026-12-05 (“Continue com os erros só do cristalino”): vanilla-parity correction of element arguments and values.

## Layout feature parity (2026-12-06)

**Measurement.** Vanilla `image` takes `format` as a string (`png`, `jpg`, `gif`, `webp`, `svg`, `pdf`) or a raw pixel dictionary with `encoding`, `width` and `height` (`lab/typst-original/crates/typst-library/src/visualize/image/mod.rs:161`, `lab/typst-original/crates/typst-library/src/visualize/image/raster.rs:300`), and `scaling` as `auto`, `"smooth"` or `"pixelated"` (`mod.rs:211`, `:629`). Raw pixels fail with "zero-sized images are not allowed", "pixel dimensions are too large" or "pixel dimensions and pixel data do not match" (`raster.rs:103`, `:118`, `:122`). Crystalline rejected both arguments, so `image-pixmap-rgb8`, `-rgba8`, `-luma8`, `-lumaa8` and `image-scaling-methods` failed.

**Decided behavior.** `requested_image_format` (`01_core/src/compiler/stdlib/figure_image.rs:513`) validates `format`; raw pixels are wrapped by `PixelFormat::encode_png` (`:583`) into a stored-deflate PNG in L1, so the image path needs no new decoder. The keys `ZeroSizedImage`, `PixelDimensionsTooLarge` and `PixelDataMismatch` carry the vanilla messages. `validate_image_scaling` (`:571`) validates `scaling` only. The exporter does not set interpolation, which matches `auto` and `"pixelated"`; `"smooth"` renders like `auto`, a residual rendering difference rather than a language one.

Provenance: base commit `66d17ba83` plus the uncommitted layout feature parity package (working tree of 2026-12-06); upstream sections compiled with the standard test preamble against the pinned vanilla `lab/typst-original/target/release/typst` and the crystalline release product binary built from that working tree.

Approved on 2026-12-06 (“Seguir sem fase”): vanilla-parity correction of layout features without a pipeline phase change.

## Measure, columns and text parity (2026-12-08)

**Measured.** Vanilla `figure` has a settable `scope: PlacementScope` field (`"column"` or `"parent"`, `lab/typst-original/crates/typst-library/src/model/figure.rs:183-202`). Tekt rejected `scope:` with “unexpected argument” (`columns-balanced-figures`).

**Decided behavior.** `figure(scope:)` is accepted, validated by `scope_from_value` and carried as the figure's own style `figure.scope` (`01_core/src/compiler/stdlib/figure_image.rs:371`, `:407-413`). A parent-scoped float is laid out as a column float, as `place(scope: "parent", float: true)` already is; spanning all columns remains open.

Provenance: base commit `a2449c152` (detached) plus this package's uncommitted changes (working tree of 2026-12-08); upstream sections compiled with the standard test preamble against the pinned vanilla `lab/typst-original/target/release/typst` and the crystalline release product binary built from the base commit and from that working tree.

Approved on 2026-12-08 (“Sim, continuar”): vanilla-parity correction of layout without a pipeline phase change.

## Option contents (2026-12-11)

**Measurement.** Base `78f9e14b2` (clean tree; release binary SHA-256 `e49163fec05716aed994ea59c5e09f490a0249ee6270f40f051896daa51d4c14`) against the pinned vanilla `a6dcd82927b2a44bb089bc9151e29566e84e7d5a` (`lab/parity/vanilla.json`), 2026-12-11. `#set figure.caption(position: horizon)` was accepted; `figure.caption(..)` refused it without a position in the source. The pinned vanilla casts to an outer vertical alignment (`lab/typst-original/crates/typst-library/src/layout/align.rs:604-645`).

**Decided behavior.** `caption_position(value, span)` gives the top or bottom position, `ExpectedTopBottomFound(repr)` for another alignment and `ExpectedFound(alignment, ..)` for another type. The set rule and the constructor share it, at the span of the value. `figure(numbering:)` checks its pattern (`compiler/stdlib/numbering.md`).

Approved on 2026-12-11 (“Continue com o próximo pacote de tekt-accepts”): vanilla-parity correction of option contents; reviewed and approved by the user on 2026-12-11 (“Sim, aprovo”).

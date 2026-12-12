# L0 — compiler/stdlib/structural/outline — outline constructors and Entry surface
Hash do Código: eab6b740

**Layer:** L1
**Exclusive consumer:** `01_core/src/compiler/stdlib/structural/outline.rs`

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/layout/outline-inline-budget.toml sha256:7995dc5e028bf26ac3bd89a9dd751f8522530af98c627211825f9b55e551a9c1

## Evidence before specification

Exclusive pure L1 consumer `01_core/src/compiler/stdlib/structural/outline.rs`. Actual shared body commit 2ca61c873/2026-06-27 changes Outline target parser and introduces Lof/Lot aliases dependent on it: thin but mechanistic cohesion evidence, distinct from old false sectioning clusters with Heading/Title/Divider. Parent catalog `00_nucleo/prompts/core/compiler/stdlib/structural/mod.md` and stdlib common owner supply boundary criteria. Lof/Lot are Crystalline extensions, not upstream counterparts. Historical probes against `9f2b6e8715237cb086899a42873660fe744622e8` retain their original snapshot limits and do not certify later pins. The October reference was `bd5ebec285505889e8ff1d4f68804ab147a699f3`. Read `lab/parity/vanilla.json` for new comparisons. Language semantics, syntax, morphology and observable diagnostics govern acceptance; enum/match/algorithm structure is mechanics. Source inspection is not inferred upstream intent.

Historical missing-entry/blockade is refined by measured clean HEAD be15d0ab73af089860d03db390508edf21a4bdac/2026-09-14T22:02:33-03:00, pinned 586e1bd43 outline 246-250,468-522,668-674: constructor/realized entries/body exist, no outline→zero/two outlines→two, Strong body→cannot outline strong. Initial entry/body proposal's direct approval receipt was not located in owner or typst-passo-1402.md; preserve full specification and provenance gap, never infer approval from code/later dependency.

Source explicitly records human confirmations for prefix/page 2026-09-14 (clean HEAD b7804e4daa9d3dd823dba5d1b828e60c845cc515/22:50:19; outline 629-667,676-693), inner 2026-09-14 (efd82c1eb08bf40c4849df53bdca8c763cecdaa4/23:18:11;629-746), indented 2026-09-15 (a159b5f18ad42eab12393b4dd101c0d6f9c1b542/from 23:46:34;524-628,798-833) and show/phase 2026-09-15 (fe3209458abaa9177f41bbf4795755916c277ae8/source 272-318,397-407). These assertions preserve bounded approvals, not silently fill missing base-entry receipt. Partial methods/filtered show and parent scoping have distinct measured obligations, not universal outline parity. Presence baseline 2ff1a23d4 exposes omitted-versus-explicit indent loss.

C021 private arity at 340, nine arguments/threshold 7; too-many-arguments-2026-10-15 inventory and later clippy-aridade-final-2026-10-16/before/callers preserve exact dirty HEAD/UTC/stat/source/hashes and 22 warnings/five arity cases. clippy-enums-2026-10-16/before/callers/probe-details/measurements preserve rustc 1.92/x86_64/rlib/candidate sizes/allocation; unsafe observer only external diagnostic, not production. Structural mechanics is not parity/AI/global memory proof. Complete historical measurements remain archived at this owner's original path.

## Exclusive current constructors and preserved Entry surface

outline(title?,depth?,indent?,target?) constructs OutlineElem with optional title Content|Str|None (first positional or named, conflict exact `outline(): não pode usar título posicional e named 'title' simultaneamente`), depth Int>=1 default 3 (zero exact `outline(depth:): depth deve ser >= 1`), indent Bool|Length|Func|Auto|None default Auto, target heading(s)/figure(s)/table(s) default Headings and measured invalid enumeration. Constructor title default None, never bake "Índice" or callback/entry text; layout supplies wording/entries. lof/lot named title only/zero positional→Content::lof/lot(target Figures/Tables), wrong exact `{fn}(title:): espera content ou string, recebeu {tipo}`. Keep pure unused ctx/world/file, no alias parser duplication; new depth/indent alias extension must delegate canonical parser, not copy. Exact named indent presence passes private carrier, aliases retain own defaults/not implicitly set-outline participants. Upstream measured depth None/target Heading default changes remain separately gated, not introduced here.

Preserve complete Entry specification: selectable function entry in Outline namespace, positional level, positive and 1-based+required Content element, optional fill Content|None default language-equivalent Repeat(dot,gap 0.15em). Public fields level/element/fill and body() semantic outlinable body, nonoutlinable exact `cannot outline {nome}`, no text/Empty coercion. Each actual headings Outline produces filtered depth/outlined document order Entry per source; none/two Outline occurrence cardinality retained, source Element Location/realized fields intact. Entry is distinct entity, no Dict/Module/stub/reuse OutlineElem. Original base-entry public gate remains receipt-verification gap above; later bounded approved methods don't license unrelated phase/default changes.

prefix() no args, contextual: outlinable Element numbering absent→None, else format correct-type counter at preserved Location→Content. page() no args, requires Element Location, consult contextual page/numbering with decimal"1"fallback→Content; absent Location explicit error/show-customization hint. No current page/flat counter/prebaked String. inner() resolves owned body/page preserving errors; with fill sequence body,Space,Box 1fr(fill),Space,U+2060,page; no fill: body,h 1fr,U+2060,page. Effective RTL isolates only body U+202B/U+202C, all body/fill/page Content. Internal fractional Box carrier does not authorize general public Box 1fr parser.

indented(prefix Content|None,inner Content,gap Length default 0.5em) requires known context before execution, then actual parent Outline or exact `must be called within the context of an outline`. Measure prefix effective FontMetrics/style+gap once. Fixed base=(level−1)*indent, callback once(level−1), Bool true→Auto/false→fixed zero legacy. Auto sums prior-level max prefixes fallback 1.2em and current hanging max; with prefix Content contains Auto-only prefix info, h(-hanging),prefix PDF Label,h(hanging-prefix width),inner; without prefix only inner. Result Block inset logical start base+hanging (left LTR/right RTL), no baked metric strings. Direct/query Entry has no parent, cannot fabricate one. During actual show realization owner injects private outline.parent.indent/key temporarily, never public Entry parent. Read prefix-info only matching key, current prefix from injected metrics. Empty Styled custom prefix-info adds no ink; private Styled PDF marker becomes SemanticKind::Label retaining visual Content.

native_outline captures private lexical show snapshot per occurrence. Native direct outline.entry equivalent where base in selector, later rule not retroactive. Default headings realization Content link to causal Location around entry.indented(entry.prefix(),entry.inner()); closure never runs in layouter. Figures/Tables/Equation/default PDF Alt exact wording retain separate incomplete scopes. No arbitrary realization-phase move beyond explicit approved show contract.

C021 final private OutlineIndentPlan fields prefix_width_pt:Option<f64>,base:Length,hanging_pt:Option<f64>,auto:bool,parent_key:i64,level:usize,rtl:bool; compositor(prefix,inner,plan) destructures once/same body. Migrate one productive/two fixture callers preserving values/None/Some/callbacks/metrics/markers/asserts, no recomputation. This supersedes audit-pending only this nominal correction, no arity expect/suppression/threshold change.

At end native_outline_entry_indented only, use ContextReadRequest::outline_entry_indented(Content::OutlineEntry(Arc::new(entry)),args.items[1].clone-or-None,args.items[2].clone-or-None,gap) same order/expressions/ownership. Private factory owned by `00_nucleo/prompts/core/compiler/eval/context_reads.md`; preserve span/Ok(result)/observe_context_read/parsing/base/hanging/RTL/errors/output. No metric/prefix/callback/result recomputation/new external API.

## Acceptance and remaining scope

Basic Outline default/title both forms/conflict/depth 2/0/wrong type/indent Bool/Length/target invalid/Lof/Lot defaults-errors remain; no upstream parity credit for aliases. Entry fields/repr/construction/body/nonoutlinable/cardinality/document order/source Location; prefix numbered/unnumbered/Page Roman I/missing Location; inner fill/nofill/strong Content/RTL; indented no parent/direct/query failure/Auto-fixed-callback/multilevel/key/RTL/None prefix/markers and show lexical snapshot, two outlines. Preserve known unresolved base approval, default differences/legacy fallback versus fail closed proposal and limited nonheading integration instead of inferring universal completion.

Private arity RED too_many_arguments→GREEN no new suppressions, old expectations satisfied/replay bodies+values, existing Grid/Table/Outline/SVG tiling before/after and full workspace/build/all-target Clippy/Rustdoc/fmt/strict-reverse lineage/Tekt no new warnings, sequential, 12 GiB/swap 0/jobs 1. No carrier-mirroring tests/global parity/PDF/UA claim. Enum size RED/Clippy large_enum_variant, three selected spans→one code/two nominal satisfied expectations in their actual owners, not request blanket exemption; no Tag/Transformation public alteration. Preserve eight indented/context replay/callback pipeline controls/frozen hash+UTC/valid graph/restricted reseal.

## Exhaustive private parent-indent decoding

### Evidence before decision

At baseline HEAD `91ea6ee911`, `compiler/stdlib/structural/outline.rs:427-446`
reads private parent indent then parent key. The actual outline producer
`compiler/eval/rules/outline.rs:106-142` encodes only Auto, Bool, Length and Func
from the exhaustive OutlineIndent domain and restores lexical state afterward.
These source observations describe the existing private schema, not proof that
an arbitrary receiver or custom style creates genuine outline parenthood.

### Contract and acceptance

Only Auto, Bool, Length and Func decode to parent indent. Explicitly list all
other current Value variants as invalid parent context, preserving the exact
`must be called within the context of an outline` error, before independent Int
parent-key validation. Never coerce None or another unsupported value to Auto,
infer parent from receiver, execute Func early, or discard the parent key.
Preserve argument/context checks, callback once(level minus one), prefix metrics,
RTL/logical inset, hanging composition, observation/replay and lexical restoration.
Test valid schema forms, absent/malformed indent/key, context-error order and
callback result/error. An added Value must force a local exhaustiveness decision.
This nominal internal correction follows ADR-0127 continuous flow.


## Readiness: explicit entry leading (2026-10-28)

### Evidence before decision

`lab/results/construction/diagnostics/readiness-fixes-2026-10-28/before.json`
and table-number-build-source.json.gz bind HEAD 212aed0449150dd296ceea13fc2be665cc5db01a,
uncommitted diffstat/UTC and sources. Current oracle is pinned to
64c5e8c02fe0394d913ead36e42ef8c1334d2107 (binary
22897f93c7c2c8589cf5913b0ce735f1c01ba711c70f55c7a350f7c4b96c0b34).
control-outline still shifts second actual Heading123.6332 vs117.5832: 6.05pt.
Current-pin typst-library/src/model/outline.rs:397-404 explicitly supplies
Block above=Par leading to descendants; :624 constructs the indented Block.
This consumer:386,535 leaves above None, selecting automatic par.spacing.
extras-before/receipt.json tests default and20pt leading: do not fit an offset.
Geometry is language, style machinery and storage are mechanics.

### Exclusive correction and acceptance

The contextual native indented() result remains its existing generated Block,
with identical inset/prefix/body/markers, but above carries effective par.leading
Length (default0.65em) retaining relative representation. Below stays automatic;
existing priority-before-magnitude collapse selects the next explicit above.
Preserve parent schema, context observation, parsing/error order, callback once,
RTL/source routing and public fields/signatures/phases/default modes.
ADR-0127 continuous parity repair; no new public contract. Test the spacing
between actual native products RED→GREEN. Revalidate custom/default leading,
original outline/article, text/glyph geometry and paint, source/query/callback
controls, earlier math/image/JPEG and full gates. Rich inherited block show-set,
depth/targets and unrelated outline extraction remain uncertified.

The readiness test's recursive frame collector must enumerate ignored leaves
explicitly, preserving its existing inner-text assertion and recursive Group,
Link, Semantic and TextReplacement behavior. A wildcard empty arm is a V16
structural failure, not an accepted exception for tests.

## Readiness: bounded numbered Outline inline budget

### Measurement before decision

readiness-fixes-2026-10-28/outline-prefix-source-evidence.json binds exact
source/owner hashes, HEAD212aed0449150dd296ceea13fc2be665cc5db01a dirty stat/UTC,
number2 build/source archive and actual paired numbered-outline cases. The
executable is92c6346f8562438618e2cd7ba57166423316ee26fc08aa597ac357c482859fd7;
oracle64c5e8c02fe0394d913ead36e42ef8c1334d2107/tree483bd6f1d8ac8810db47b65336d402647955fd17,
executable22897f93c7c2c8589cf5913b0ce735f1c01ba711c70f55c7a350f7c4b96c0b34.
The non-Ref numbered controls retain different fill/word positions. Source
stdlib structural outline.rs:319-391 emits Empty prefix-info, a nonweak negative
hanging compensation, the original marked textual prefix and gap inside an inset
Block. style_scope.rs:133-167 preserves Label semantics through the parent-line
inline subframe; sub_frame.rs:724-748 retains its actual horizontal advance.
inline_allocation.rs:283-294,488-530 rejects the two known custom markers;
:61-64,341-346 refuses every negative absolute H. These explicit refusals are
source evidence, not proof of every causal/rendering obligation. Actual local
certificate and composed-line REDs must fail before productive implementation.
Source counts/styles/positions and preserved semantic envelopes are language
obligations; the certificate's representation and fallback route are mechanics.
No upstream intent is inferred or old floating-point hypothesis resurrected.

### Exclusive correction and acceptance

Keep this producer's existing body, argument/context validation, callbacks and metadata exactly. Its standard plain-Text prefix/Empty prefix-info are the positively recognized subset of the shared budget contract; rich prefixes and all other forms keep their current representation and semantics. No productive algorithm or public API changes belong here; do not replace compensation with spaces, resolved offsets, different source children or a special compiled string. This owner pins the existing producer shape consumed by the certifier, not ownership of its algorithm.

ADR-0127 continuous internal parity/certificate correction, separate from the
pending physical-phase approval. L0/pins first, meaningful RED→GREEN, V15/V26
before resealing, full source-language/PDF/SVG and technical gates. Keep all
historical/JPEG controls and remaining readiness negatives; do not relax any
metric, suppress diagnostics or claim general rich-prefix/RTL/wrapping parity.

## Layout family package

`outline(target:)` accepts heading, figure and table selectors and `figure.where(kind: table|image)`; other selectors fail explicitly. Calls record their presence bits, a positional title included.

Approved on 2026-11-26 (“Aprovo A–E”): `00_nucleo/diagnostics/layout-package-2026-11-26.pt-BR.md`.

## Diagnostic catalog migration (ADR-0133)

Batch `batch3` (ADR-0133): the diagnostics of this unit are keyed messages (`NumberMustBePositive`, `ExpectedOutlineEntry`, `ElementMustHaveLocation`, `TryShowRuleOutlineEntry`, `MustBeInOutline`, `TextNotLocatable`, `OutlineTargetUnsupported`, `MissingArgument`, `UnexpectedArgument`, `ExpectedFound`, `ContextRequired`), with typed arguments; the English text of each key is the language's text, confirmed against the pinned vanilla, and the invented Portuguese messages were replaced. The unit no longer builds message text. The test doubles of this owner follow the new `FileError::NotFound(path)` and keyed `World` signatures of ADR-0133; no production message of this owner changed. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

Batch `finalE` (2026-12-02), External audit: The outline entry body errors are keyed (`CannotOutline`, `cannot outline {0}`). Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Math argument morphology parity (2026-12-07)

Measurement (base commit `1633ff9adf3d9c53a31275138094fcb938c6bd10`, clean tree, release binary SHA-256 `431fb775fc8933efe18cd2d4bfae08e7dae77076f413f24ee5b6c56a2cf9b3a3`; pinned vanilla `a6dcd82927b2a44bb089bc9151e29566e84e7d5a`, SHA-256 `e36333ee02be2066646ad632996d92468af9a60b834c6e518ce00ccf3221bb3b`): vanilla's `indent` accepts a symbol by casting it to a function (`lab/typst-original/crates/typst-library/src/foundations/value.rs:653–658`, `lab/typst-original/crates/typst-library/src/foundations/symbol.rs:133–138`), so `repr(outline(indent: sym.chevron.l.curly).indent)` is `(..) => ..` (`math/delimited.typ`, `math-lr-sym-func-repr`), `sym.arrow.r` casts to its accent function, `sym.floor.l` to `floor`, and `outline(indent: sym.plus)` fails with `symbol + is not callable`. At base Tekt rejected every symbol with `expected relative length, function, or auto, found symbol` (`01_core/src/compiler/stdlib/structural/outline.rs:606–618`).

What must hold: a symbol given to `indent` casts to the accent function of `00_nucleo/prompts/core/compiler/stdlib/structural/math/accent.md` or the left/right function of `00_nucleo/prompts/core/compiler/stdlib/structural/math/lr.md`, and is then a function indent; a symbol with neither fails with the `SymbolNotCallable` key. The given indent is readable as the `indent` field (`00_nucleo/prompts/core/compiler/eval/bindings/field_access/content_methods.md`, same section).

Approved on 2026-12-07 (“Sim, continuar”): vanilla-parity correction of math morphology without a pipeline phase change.

## Image figure target (2026-12-12)

Measurement (HEAD `e330e9760770554aa7959ac10ee82b26eafb4a02`, clean tree, debug binary SHA-256 `a257bc3ab2ac4e396ba8ae759a8c551b1b2f346f4bf04ce90ef6cc35f0db5dee`; pinned vanilla `a6dcd82927b2a44bb089bc9151e29566e84e7d5a`, SHA-256 `e36333ee02be2066646ad632996d92468af9a60b834c6e518ce00ccf3221bb3b`; cases and output in `lab/results/construction/diagnostics/figure-outline-parity-2026-12-12/`, 2026-12-12T20:59Z): `figure.where(kind: image)` was cast to the all-figures target. What must hold: it casts to `OutlineTarget::Images` (`00_nucleo/prompts/core/entities/elements/outline.md`); `figure` and the `"figures"` string stay the all-figures target.

Approved on 2026-12-12 (“Approve phase change”): figure outlines move from layout to the post-introspection eval realization (ADR-0127 pipeline phase change), as a vanilla-parity correction.

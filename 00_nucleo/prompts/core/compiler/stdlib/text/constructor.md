# L0 — stdlib/text/constructor
Hash do Código: 5d4e4806

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/paragraph-break-policy.toml sha256:41e38095ab33ab1710ba11f43d6a5ca50def5a703f77a0001a066b72964c4165
- 00_nucleo/prompts/_nuclei/paragraph-costs.toml sha256:d6c54bdd10c4ee5884a9a46bbdabaad3ffdea3aa0e4ad905411f6b43d1b6286b
- 00_nucleo/prompts/_nuclei/svg-preparation.toml sha256:fe0ab743c1021c51893406cde3ae40925535e1739888ef9b8287f66edfdaf896
- 00_nucleo/prompts/_nuclei/text-gradient-paint.toml sha256:fa3c28e2415136777f2f215bb4e3e2cf8501a15ecb41b063d5368e232e7ccd4d
- 00_nucleo/prompts/_nuclei/text-size-affine.toml sha256:c8570ec5f4f32c0805587230cafc796f35e5ee7c9f8e634e13d807db2afb6e00

Layer: L1
Exclusive consumer: `01_core/src/compiler/stdlib/text/constructor.rs`

## Evidence before specification


`01_core/src/compiler/stdlib/text/constructor.rs:36`, `01_core/src/compiler/stdlib/text/constructor.rs:190`, `01_core/src/compiler/stdlib/text/constructor.rs:198` identifies the current ownership boundary. This inspection is not a new bilateral parity measurement or proof of upstream intent. Historical decision evidence retains its original snapshot qualifications in `lab/results/construction/diagnostics/sanitization-parser-stdlib-history.md`.



Historical probes against `9f2b6e8715237cb086899a42873660fe744622e8` retain their original snapshot limits and do not certify later pins. The October reference was `bd5ebec285505889e8ff1d4f68804ab147a699f3`. Read `lab/parity/vanilla.json` for new comparisons. Language semantics, syntax, morphology and observable diagnostics govern acceptance; enum/match/algorithm structure is mechanics. Source inspection is not inferred upstream intent.

Hyphenation policy 52 controls, hardcoded overhang 20, configured costs 66 and widow/orphan 78+24 source/state/initial/before receipts are preserved in correcao-politica-hifenizacao/correcao-hardcode-paragrafo/correcao-custos-paragrafo/correcao-viuvas-orfas-2026-09-28 diagnostics. They distinguish ignored versus typed policy, shared exterior costs from partial run styles and certified regional protection. first-policy-green.log has 5policy tests passing but 4long-type errors: local helper needed integer versus global type_mismatch int; existing length helper already uses language names. after-first-resultados/proveniencia refutes refusing glyph-neutral cost channels while integral Styled factoring already occurs before Par. No intent inferred.

TS1 `lab/results/construction/diagnostics/text-argumentos-2026-10-17/` before/morph-before/audit preserve dirty HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, UTC/status/stat/source/L0/binary/argv and historical pin. Named em/affine/nested-size and six typed positional permutations expose early size collapse/body extraction. Human approval manifest `771f5fd3d36545eb4b4fb7f0c0f2c91061470d1f010fc9a887b001a636d8feba` covers full size/test integration under 12GiB/zero swap, no release/merge/push; equality/RG1 remains independent.

## Exclusive current constructor contract


Own native_text and its private length/weight/style/lang/font/edge validators. TS1 supersedes the old initial-color restriction: body accepts Content|Str|None, typed positional size/fill search spans the argument list, and named properties take priority without consuming positional values of the same type. Missing body is `missing argument: body`; remaining positional arguments fail `unexpected argument`.

Accept the current VANILLA_TEXT_SET_PROPS closed set, with the same validation and transport as the set-rule owner. Known but uncaptured fields retain the existing accepted-without-effect scope limitation; unknown names, including bold/italic, fail `unexpected argument: {name}`. Preserve implemented transports: size Length -> Size(Length), fill Color -> Fill (None fails the paint cast; Gradient/Tiling transport remains separate), weight raw Int or symbolic Str -> Weight(u16), style normal|italic|oblique -> text.style, tracking Length -> Tracking, lang BCP-47 Str -> Lang, font Str|Array[Str]|Dict -> FontList, top-edge/bottom-edge named metric or Length -> their custom values, horizontal Dir -> text.dir, variations Dict -> folded text.variations through FontVariations::from_value.

Font accepts one family, a nonempty string array, named dict with required family and optional variant/weight/style, or legacy family-keyed variants/variant arrays. Empty fallback fails `font fallback list must not be empty`. Top-edge metrics are ascender/cap-height/x-height/baseline/bounds; bottom-edge baseline/descender/bounds. Invalid metrics use edge_cast_error. Vertical ttb/btt fails `text direction must be horizontal`. Preserve `unknown font weight name: {name}` and `unknown font style name: {name}`.

Accumulate Styles and return Content::Styled, or direct body when empty. Reuse the set-rule error helpers (type_mismatch, expected_length_error, edge_cast_error), not duplicated literals. Validators remain private, only native_text is reexported. No World/context/file reads. This unit owns constructor validation; set-rule dispatch and shared pinned properties remain with their actual owners.



TS1 typed positional search chooses first castable Size Length and Color anywhere, unless that named property is present; named presence takes precedence without consuming corresponding positional type. Keep Args occurrence/spans and named validation. Remaining body Content/Str/None→Empty, required; reject leftover/body-named with measured pinned message/hint, no argument/body reevaluation or font/region read. Full Size Length remains typed through Styles. Gradient/Tiling retain historical partial rejection/message/span, not bogus expected-gradient/found-gradient or fake solid support. Their explicit V19 group shares missing textual Paint-carrier policy; None/other invalid types use measured Paint error. Fill/render carrier is separate pending work.

hyphenate Bool|Auto transports text.hyphenate without body/other-style changes, using last named occurrence value_span or synthetic args.span. Its dedicated local long-name cast helper boolean/integer/string supersedes only initial type_mismatch reuse for this property; do not change global helper/type_name/public API. overhang Bool uses same custom/error channel as set owner and last overhang value_span, no new TextStyle field. costs uses shared parser and last named value_span/synthetic args.span; apply components without clearing inherited fields/body and no Sink warning invention.

Only text.costs.hyphenation/runt/widow/orphan enter preparer's glyph-neutral Styled whitelist. Shared exterior paragraph cost is read after temporary preparer push restores, not per partial fragment; complete Style factoring remains existing realization-before-Par, no new word boundary/space or phase. Defaults retained. Regional widow/orphan is validated/transferred here, selection/admission only canonical `00_nucleo/prompts/core/compiler/layout/paragraph_pagination.md` certificate, preserving refused geometries and default/strategy rules. No arbitrary variable-width/partial-context expansion.

## Acceptance and limits

Preserve all constructor forms/recognized validation/unimplemented known-field explicit limitations, errors/hints/spans/body/fields/native identities and public signatures/default/phase/compatibility. Meaningful RED→GREEN tests before code for hyphenate type/transport, overhang/body, all Ratio costs/empty/invalid/fold/error priorities and typed size/cast permutations/signed-zero/negative/restoration/Raw/Heading/math/capture/show/duplicate spans. Runtime regional tests certify only owner-approved subset; constructor success alone is no effect/geometry proof. Valid 1:1/pins before restricted reseal/full suites/build/lint/Clippy/Rustdoc/fmt/reverse lineage. Existing Fill Gradient/Tiling/other accepted-without-effect fields/equality debts remain separately inventoried, never erased by full-size completion.

## Ratified A/B direction defaults — 2026-11-01

### Measurement and approval before code

Source anchors and runtime counterexamples are preserved in
`lab/results/construction/diagnostics/issue-8990-residuals-2026-10-31/`
before receipts, pinned-documentation.json and gate-default-direction-proposal.md.
Current source/owner bytes, exact concurrent diffstat and UTC are fixed in
`lab/results/construction/diagnostics/issue-8990-ab-2026-11-01/before-state.json`.
The same causal paths still read only explicit text.dir or discard Auto; the
operator delegate does not establish a local mathematical base. Those are
language defaults/semantic bidi inputs; font IDs/IR/byte equality are mechanics.
The human explicitly approved A and B on 2026-11-01, preserved in approval.json,
for proposal SHA-256 a2a9737c7960cb400b2899ac60c3b02e04f0823f6a9cc388ceee385663f214ca.
ADR-0127 default gate is satisfied for this bounded package only.

### Exclusive responsibility

Transport Value::Auto at canonical text.dir in the returned Styles. Keep horizontal Dir validation, errors, argument evaluation, body and all other properties unchanged; resolve only at layout after lexical composition.

### Acceptance and limits

Require tests first and functional RED before implementation, then GREEN;
measure he/ar/en/absent language, explicit LTR/RTL, Auto reset, inherited
language and scope restoration, geometry/paint and existing RTL #8990 controls.
Keep the six prior physical RTL-Hebrew punctuation negatives separate; this
package does not ratify a new fallback-font policy or general RTL mathematics.
Revalidate core/math/shaper tests, RAM-only build, lint and paired lineage,
with exact source/UTC/diffstat provenance and restricted resealing after a
valid V15/V26 graph. Preserve all concurrent changes and every other owner
responsibility; no commit/push, new public API, Nucleus or phase is authorized.


## Approved SVG/SVGZ materialization — 2026-11-01

Human approval: `lab/results/construction/diagnostics/svg-svgz-2026-11-01/approval.json`. Preserve unrelated contracts.

Capture the existing boolean text.fallback property in the existing custom style channel for the approved SVG preparation context, including alias/set/constructor scopes. Invalid values report expected boolean; no public field or signature is added. Ordinary text fallback remains outside this SVG feature and is not silently certified. Preserve all other text casts and behavior.

## Approved text gradient package

On 2026-11-24 the owner approved (“Aprovo o pacote”) the scope in
`00_nucleo/diagnostics/text-gradient-fill-package-2026-11-24.pt-BR.md`, including
the measured RED cases and the limits. Named fill accepts Color and Gradient; positional fill selects the first Color or Gradient. A gradient with explicit relative self is rejected at its argument with `gradients and tilings on text must be relative to the parent` and hint `make sure to set `relative: auto` on your text fill`. Tiling keeps the previous error. Other values keep the paint cast error.
Apply the pinned text-gradient-paint nucleus. Verify a gradient case that asserts
paint, a solid control and the absence of tiling on this route.

## Diagnostic catalog migration (ADR-0133)

Batch `batch4`: the errors of `text()` are keyed (`ExpectedFound`, `Expected` with the quoted weight and style names, `PositionalNamed`, `MissingArgument`, `UnexpectedNamedArgument`, `TextDirectionHorizontal`, `TextPaintRelativeParent` with `TrySetRelativeAuto`, `FontFallbackEmpty`, and the crystalline-only `TilingTextFillUnsupported`, `FontWeightOutOfRange`, `FontDictFamilyMissing`); the language-code error of `Lang` is `External`. The length and edge errors still come from `compiler/eval/rules.rs`. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

Batch `finalE` (2026-12-02), External audit: An invalid `lang` of the `text` constructor reports the keyed `ExpectedLanguageCode` returned by `Lang::from_str`. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.


## Value-cast parity (2026-12-04)

**Measurement.** Base `01_core/src/compiler/stdlib/text/constructor.rs:148-158` cast the body of `text` from content, string or none, and `parse_text_font` (`:396-460`) knew strings, string arrays and the crystalline legacy dictionaries. Vanilla content casts accept a symbol (`lab/typst-original/crates/typst-library/src/foundations/value.rs:644-649`) and a font family is a string or `(name: str, covers: "latin-in-cjk" | regex)` (`lab/typst-original/crates/typst-library/src/text/mod.rs:995-1065`). Probes: `#text(sym.diamond)` and `#set text(font: (name: "Ubuntu", covers: regex("\\d")))` — vanilla ok, crystalline error.

Provenance: base commit `9191afc6d`; probes compiled with the pinned vanilla `lab/typst-original/target/release/typst` and the baseline crystalline binary `/dev/shm/pkgA/typst-base`, as listed in `/dev/shm/pkgA/sections.tsv` (upstream suite sections that only crystalline rejects).

**Decided behavior.** The body accepts a symbol. `font_family_name` reads a `(name, covers)` dictionary, validates `covers` (`"latin-in-cjk"` or a single-class regex, else the keyed error `CoverageRegexSingleClass` with hint `CoverageRegexPerLetter`) and yields the family name. Coverage filtering itself stays unimplemented (the existing `Covers` scope-out): a covered family is used for every character.

Approved on 2026-12-04 (“Erros só do cristalino”): vanilla-parity correction of value casts.

## Spacing, smallcaps and bibliography parity (2026-12-08)

Vanilla `typst-library/src/text/mod.rs:347-349` declares `text.spacing: Rel<Length> = 100%`; `typst-layout/src/inline/shaping.rs:1274-1288` replaces each space advance by `spacing` relative to it, with the length converted at the glyph's own size (so `em` follows a synthesized script size). Base crystalline accepted `spacing` without effect (`stdlib/text/constructor.rs:306`, warning at `eval/rules/set/text.rs:608`) and measured `measure(super(text(spacing: 100% + 1pt + 1em)[A B])).width` as 7.66pt against vanilla 13.67pt; the candidate measures 13.67pt. Measured on 2026-12-08 with the section preamble of the upstream suite, base binary from HEAD `bb216ad38` and the candidate from the uncommitted working tree on that HEAD, against the pinned vanilla `lab/typst-original/target/release/typst`.

`text(spacing:)` casts ratio, length or relative length to a relative length (`ExpectedFound(relative length, ..)` otherwise) and carries it as `text.spacing`. The shared cast `text_spacing` is used by `#set text` too.

Approved on 2026-12-08 (“Sim, continuar”): vanilla-parity correction without a pipeline phase change.

## Text option values (2026-12-10)

**Measurement.** Base `621810f18` (clean tree; release binary SHA-256 `923ab9daf55c438f03591854ac6fc8f02dc948eacb12a63b0c6138cf1daf0575`) against the pinned vanilla `a6dcd82927b2a44bb089bc9151e29566e84e7d5a` (`lab/parity/vanilla.json`), 2026-12-10. 144 option lists were compiled as `#set text(..)`, `#show: set text(..)` and `#text(..)[x]`, comparing acceptance, message, hints and position: 58, 58 and 47 agreed. The pinned vanilla casts every occurrence of every settable option, in declaration order, before it looks at the body or at leftover arguments (`lab/typst-original/crates/typst-library/src/text/mod.rs:91-924`; casts at `:1303-1410`, `text/lang.rs:519-614`, `text/font/tag.rs:85-117`). The base constructor accepted any value of an option it does not apply (`constructor.rs:300-307`) and reported the others at the span of the whole call.

**Decided behavior.** `check_text_options(args)` casts the named options in the order of `VANILLA_TEXT_SET_PROPS`, each occurrence at its own value span, and returns the first failure. `native_text` and `#set text` call it once before applying anything. Accepted values:

- `fallback`, `overhang`, `kerning`, `ligatures`, `discretionary-ligatures`, `historical-ligatures`, `slashed-zero`, `fractions`: boolean; `hyphenate`: boolean or auto; `cjk-latin-spacing`: none or auto.
- `stretch`: ratio; `size`, `tracking`, `baseline`: length; `spacing`: relative length; `stroke`: the shared stroke cast, or none.
- `lang`: a two or three letter code. A failed `xx-YY` whose halves are both valid adds the hint `LangRegionSeparate`. `region`: none or a two byte ASCII code (`ExpectedRegionCode`). `script`: auto or a three to four byte ASCII code (`ExpectedScriptCode`).
- `dir`: horizontal direction or auto.
- `alternates`: boolean or an integer that fits 32 unsigned bits. `stylistic-set`: none, an integer in 1..=20, or an array of them (`StylisticSetRange`).
- `number-type`: `"lining"`, `"old-style"` or auto; `number-width`: `"proportional"`, `"tabular"` or auto.
- `features`: an array of tags, or a dictionary from tag to an integer that fits 32 unsigned bits. Tag errors are those of `validate_axis_tag`; every entry error ends with `TagOccurredAt(index, repr)`; an array entry that is not a string, or that contains `=`, also gets `FeaturesUseDictionary`.

A string option admits a symbol. `font` is checked for its outer type only, and `none` is left to the family parsers, which refuse it: the crystalline dictionary with regex keys evaluates to `none` and is read from the syntax by `#set text`. Inner font errors stay with those parsers. After the body, the first leftover argument in source order, positional or unknown, is the error, at its own span. All other errors of the constructor use the span of the offending value.

**After.** With the uncommitted working tree of this package all 144 lists agree in the three forms. A second set of 63 lists, written after the implementation, went from 36, 36 and 25 to 56, 56 and 57.

**Limits.** The remaining differences of the second set predate this package: the shared stroke cast words a `dash` of a wrong type and several unknown keys differently; font dictionaries without `name` and, in `#set text`, arrays with a wrong entry have their own messages; a font that fails inside its parser is reported after the other options; and `weight` refuses integers outside 16 bits, which the pinned vanilla clamps.

This package validates values. An option that had no effect still has none; `text(..)` stays silent about it and `#set text` keeps its warning.

Approved on 2026-12-10 (“Continue com o próximo pacote de tekt-accepts”): vanilla-parity correction of text option values.

## Quotes by language and region (2026-12-23)

**Decided behavior.** `text(region:)` carries the region in upper case as
`text.region`, and `none` clears it, as `set text` does.

Prepared on 2026-12-23 after the request relayed by the coordinating session (“Peça para eles continuarem”): vanilla-parity correction of automatic quotes by language and region, without a pipeline phase change; reviewed and approved by the user on 2026-12-23 (“Sim, aprovo”).

## Text stroke (2026-12-25)

What must hold: `text(stroke:)` and the set rule share `text_stroke`, which sends `none` or a `Stroke` with its declared fields on the `"text.stroke"` channel. Scope and measurement: `entities/layout_types.md`.

Prepared on 2026-12-25; reviewed and approved by the user on 2026-12-25 (“Sim, aprovo”).

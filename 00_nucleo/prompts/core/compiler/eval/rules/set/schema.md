# L0 — eval/rules/set/schema
Hash do Código: 963ee560

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/set/declared-properties.toml sha256:f6c29c882bcf71b8a9c01b5821c5de90850ae02f92c81cc18162cdfd6299a5db

**Layer:** L1
**Exclusive consumer:** `01_core/src/compiler/eval/rules/set/schema.rs`
**Governance:** ADR-0107, ADR-0127, ADR-0129, ADR-0132.

## Contract

Own the closed table of settable properties per element and the types each admits,
in the order and wording of the language's own diagnostic, and the pure check of
evaluated arguments against it. Element keys come from native identity, never from
source text; distinct elements with the same public name have distinct keys.

A positional argument fails with `unexpected argument` at its span, except for the
elements whose language schema admits one. An unlisted name fails with
`unexpected argument: NAME` at the argument span. A value outside the listed types
fails with `expected TYPES, found TYPE` at the value span; `, found TYPE` is omitted
for a string when the list contains string literals. String and Symbol satisfy
string; content admits content, string, symbol and none; relative length admits
length, ratio and relative; function admits callable types. An integer where a length is
listed adds the hint `a length needs a unit - did you mean Npt?`. A property with no listed
types has only its name checked. The check decides no effect, performs no conversion
and changes no style. Crystalline extension names are listed explicitly.

The table belongs to the pinned reference. An element absent from it is not checked.

## Acceptance

Each element's names and types are compared with the pinned reference by probe:
no listed name is refused there, no unlisted name is accepted there. Unit controls
cover each type group, literals, positional arguments, duplicate public names and spans.

## Evidence

Approved on 2026-11-24 (“Aprovo A–F”): `00_nucleo/diagnostics/set-contract-package-2026-11-24.pt-BR.md`.
The table was extracted from the diagnostics of the pinned reference with an
inadmissible value for every parameter.

## Get rules package

Own the get-rule read of a settable property: `get(element, field, styles)` answers whether the field is readable and, when it is, its value. Readable fields are the listed properties, the fields of `text` and `page`, `strong.delta`, `math.equation` and `math.root.index`, less the write-only names the language refuses (`block.spacing`, `circle.radius`, `square.size`, `pad.x`, `pad.y`, `pad.rest`, `grid.gutter`, `table.gutter`, `table.numbering`, `math.mat.gap`).

The value folds the declarations recorded by set rules, outermost first, over the field's default. Defaults are a table measured against the pinned vanilla, written as language source and evaluated in the standard scope. Folding follows the language: a relative length is read as relative, a length in absolute points where the language resolves it; sides and corners merge per side and read as one value when all four are set and equal, else as a dictionary of the set sides in language order; strokes merge per specified field and read as strokes; `block.spacing` declares `above` and `below`, an explicit `above` or `below` in the same rule wins, and both read as given; `box.baseline`, `par.first-line-indent`, `text.costs`, `text.variations`, `text.features`, `text.font`, `text.weight`, `text.size`, `page.width`, `page.height` and `page.margin` read in the language's form. `text.fill` reads the typed paint when the chain has one. `document.author` and `document.keywords` read a string as an array; a field typed content and not string reads a string as content. Any other field reads the latest declared value as given; a relative-length field reads a length or ratio as relative.

The read decides no effect and changes no style; layout keeps its own channels.

Approved on 2026-12-01 (“Aprovo A–D”): `00_nucleo/diagnostics/get-rules-package-2026-12-01.pt-BR.md`.

## Diagnostic catalog migration (ADR-0133)

The element schema check reports `UnexpectedArgument`, `UnexpectedNamedArgument`, `Expected` and `ExpectedFound` with `TryLengthUnit`. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Argument and value parity (2026-12-05)

**Measurement.** Vanilla lower-cases every family name, including the `name` of a `(name:, covers:)` dictionary, and reads a family without `covers` back as a string (`lab/typst-original/crates/typst-library/src/text/mod.rs:980`; `text/font.typ:text-font-covers-reflection`). Crystalline `font` (`01_core/src/compiler/eval/rules/set/schema.rs:1124-1133` at the base) lower-cased only plain strings.

**Decided behavior.** `text.font` reads a dictionary family back with its name lower-cased and `covers` unchanged, or as a lower-case string when it has no `covers`. RED-first test: `font_families_read_back_in_lower_case`.

Provenance: base commit `28206150d` (clean tree). Each upstream section was compiled with the pinned vanilla `lab/typst-original/target/release/typst` and with the crystalline release binary built from that commit, then from the uncommitted working tree of this package (`/dev/shm/build-pkgC/release/typst`, files listed by `git diff HEAD --stat`); the scratch sections ran from a temporary directory under `lab/typst-original/tests`, removed afterwards.

Approved on 2026-12-05 (“Continue com os erros só do cristalino”): vanilla-parity correction of element arguments and values.

## Floating placement parity (2026-12-07)

**Measurement.** Vanilla `place` declares `alignment` as a positional, settable `Smart<Alignment>` (`lab/typst-original/crates/typst-library/src/layout/place.rs:85-87`): `set place(auto, float: true)` and `set place(top)` compile, while `set place(1)` and a second positional report `unexpected argument`. Crystalline `check_argument` (`01_core/src/compiler/eval/rules/set/schema.rs:83` at the base) rejected every positional of `place` with `unexpected argument` (`layout/flow/place.typ:place-float-align-auto`).

**Decided behavior.** `check` admits the first positional of `place` when it is an alignment or `auto`; any other positional, or a further one, keeps `unexpected argument`. RED-first test: `place_admits_one_alignment_or_auto_positional`.

Provenance: base commit `1932bf904` (clean tree) plus the uncommitted working tree of this package (2026-12-07; files listed by `git diff HEAD --stat`). Upstream sections were compiled with the standard test preamble and `--root lab/typst-original/tests` against the pinned vanilla `lab/typst-original/target/release/typst` and the crystalline release product binary built from the base commit and from this working tree; the scratch sections ran from a temporary directory under `lab/typst-original/tests`, removed afterwards.

Approved on 2026-12-07 (“Sim, continuar”): vanilla-parity correction of floating placement without a pipeline phase change.

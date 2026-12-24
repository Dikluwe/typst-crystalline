# L0 — compiler/stdlib/structural/math/cases
Hash do Código: 7767916b

**Layer:** L1
**Exclusive consumer:** `01_core/src/compiler/stdlib/structural/math/cases.rs`
**Governance:** ADR-0107, ADR-0108, ADR-0109, ADR-0127, ADR-0129, ADR-0130.

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/content/symbol-identity.toml sha256:5060f0989415e92d54eab2a82afd84ba11472aef635d15830f9fb6ee3469aea9

## Measurement before decision

At the uncommitted working tree captured in `lab/results/construction/diagnostics/atomizacao-stdlib-math-cases-2026-09-30-before.json.gz`, `01_core/src/compiler/stdlib/structural/math.rs:724-942` contains `MathCasesOptions`, delimiter cast/matching, option application, child conversion and the native. `math/matrix.rs:20,131` consumes the same delimiter cast. The `p1430` test filter passed 22 tests before movement. This is a structural regression baseline, not a timing result or a new bilateral vanilla measurement.

## Language contract

Own `math.cases` with variadic children, including zero, and named `delim`, `reverse` and `gap`. Preserve defaults, order, source spans, duplicate detection, cast errors and explicit-presence bits. Unknown named and `children:` remain errors. Convert Content, LocatedContent, String, Symbol and None children to the existing semantic Content, including MathIdent-to-MathText normalization; other types receive the existing content-cast error. Construct the complete `Content::MathCases` carrier without layout or splitting `&`.

Own the delimiter cast shared by cases and matrix. Accept none, a single valid delimiter in a string or symbol, or an array of exactly two delimiter values. Validate a single Unicode character using the existing opening/closing/fence classification, and infer its partner as in the section of 2026-12-23 below. Array entries validate individually; empty, multiple-character and invalid delimiters retain their current diagnostics. The matrix owner calls this function directly and does not duplicate its policy. The layout cases consumer continues through the existing stdlib bridge.

`reverse` accepts boolean only. `gap` accepts Relative, Ratio or Length and retains the relative and absolute components. Named presence marks its bit even when the value equals the default. Set rules still supply cascaded values without marking explicit presence. The parent `math.rs` owns only static binding registration; the structural hub reexports `MathCasesOptions`, `math_cases_delim` and `apply_math_cases_option` directly from this child. No public signature, default, pipeline phase or compatibility change is authorized.

## Acceptance

The P1430 regression filter and full core suite remain green. A local regression verifies the pair made from a single delimiter. `cargo build` and `crystalline-lint .` have no new blocking violations. Header ownership is 1:1. No speedup is claimed without separate measurement.

## Approved batch E integration

Measurement: pre-E inputs and bilateral reflection in
`lab/results/symbol-identity-2026-10-23/{baseline.json,before/receipt.json,additional/receipt.json}`.
The owner approved the native Symbol declaration on 2026-10-23.
Preserve the selected raw Symbol as Content::Symbol when casting a content argument; preserve quoted/numeric/manual legacy carriers and argument diagnostics. Matrix comma syntax recognizes the native Symbol comma without altering the payload.
Preserve the existing unit responsibility and all other variants/effects; no public contract beyond the approved Content addition or phase move.

## Diagnostic catalog migration (ADR-0133)

Batch `batch3` (ADR-0133): the diagnostics of this unit are keyed messages (`ExpectedExactlyOneCharacter`, `InvalidDelimiter`, `ExpectedDelimiterCount`, `UnexpectedNamedArgument`, `ExpectedFound`, `DuplicateArgument`), with typed arguments; the English text of each key is the language's text, confirmed against the pinned vanilla, and the invented Portuguese messages were replaced. The unit no longer builds message text. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.


## Value-cast parity (2026-12-04)

**Measurement.** Base `01_core/src/compiler/stdlib/structural/math/cases.rs:103-132` rejected symbol content for `delim` (`$ cases(delim: bar.v, a) $`). Vanilla `lab/typst-original/crates/typst-library/src/math/matrix.rs:250`.

Provenance: base commit `9191afc6d`; probes compiled with the pinned vanilla `lab/typst-original/target/release/typst` and the baseline crystalline binary `/dev/shm/pkgA/typst-base`, as listed in `/dev/shm/pkgA/sections.tsv` (upstream suite sections that only crystalline rejects).

**Decided behavior.** Symbol content is read as its text, like a symbol.

Approved on 2026-12-04 (“Erros só do cristalino”): vanilla-parity correction of value casts.

## Partner of a single delimiter (2026-12-23)

Measurement (base commit `68b2954a75`, clean tree; pinned vanilla SHA-256 prefix `e36333ee02be2066`; 2026-12-23): `$mat(delim: ")", 1, 2; 3, 4)$` draws `( )` where vanilla draws `) (`; `delim: "⟦"` draws `⟦ ⟦` where vanilla draws `⟦ ⟧`.

Source: `lab/typst-original/crates/typst-library/src/math/matrix.rs:311-325` (`find_matching`) and `:347` (the given delimiter opens).

Classification: language.

What must hold: a single delimiter is always the opening one. Its partner is `]`/`[` and `}`/`{` for brackets and braces; the next code point for another opening character, the previous one for another closing character; itself for a fence.

Approved on 2026-12-23 (“Sim, pacote gap/delim”): delimiter pairs follow vanilla; reviewed and approved by the user on 2026-12-23 (“Sim, aprovo”).

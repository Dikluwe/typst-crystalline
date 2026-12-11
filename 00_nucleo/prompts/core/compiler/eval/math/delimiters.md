# L0 — compiler/eval/math/delimiters
Hash do Código: 851f3922

## Ownership and evidence

Layer L1. Exclusive productive consumer: `01_core/src/compiler/eval/math/delimiters.rs`. At HEAD `e754ab364a221dbe344852178e84bd42b02c463e` with a clean tree, `01_core/src/compiler/eval/math.rs:1555-1671` contains the extracted behavior. SHA-256, time and initial state are recorded in `lab/results/construction/diagnostics/atomizacao-eval-math-2026-09-30-before.json.gz`.

## Contract

Parse delimiters and vector-syntax options with existing errors. Preserve signatures, language semantics and diagnostics from `00_nucleo/prompts/core/compiler/eval/math.md`; preserve pipeline phase, defaults and compatibility. Extraction remains internal to L1, without I/O or mutable global state.

## Acceptance

The L1 suite and math tests must pass; `crystalline-lint .` must validate ownership and hashes. Do not infer performance gains.

## Nominal Value exhaustiveness

### Evidence before decision

M1 at compiler/eval/math/delimiters.rs:19 and M2 at :28 were read with current
L0 before prescription. The uncommitted tree has HEAD
`06848cdcb5450f2c555626bf116bc7acd82bd82b`;
`lab/results/construction/diagnostics/tekt-v16-math-value-2026-10-16/before.json.gz`
retains UTC, status, git diff HEAD --stat and full hashes. Value has 39 variants;
the measured fallback arms are internal and currently uniform. These are Rust
evolution warnings, not evidence of functional failure or improved AI reading.
Do not infer upstream intent.

### Contract and acceptance

M1 parse_delim_val accepts Str/Symbol, None and Array; explicitly group the other
35 current variants to return None in the same arm. M2 parse_delim_char accepts
Str/Symbol and None; the other 36 return None. Preserve string aliases, Unicode
pairs, the first character of Symbol/string and every array default: invalid/
empty first entry becomes NUL, absent/invalid second repeats the first, excess
entries are ignored.

Replace only each selected wildcard with the nominal complement of current
variants and retain one shared result body. Informational V19 is legitimate for
identical results/effects and remains visible. Do not duplicate bodies, create
a facade helper, use a catchall binding/exemption or change configuration to
hide V16. Unused payloads may keep internal `_` patterns within named variants.
Public signatures, carriers, phase, defaults and diagnostics remain unchanged.

Before implementation write local accepted/rejected and specified morphology/
presence controls. Preservation controls pass before/after; RED is current V16
and evolution in a real workspace copy: a sentinel added to copied Value must
be rejected at each selected decision (the current fallback absorbs it).
GREEN requires E0004 at those points, zero selected V16, only equivalent new
V19 and no other new diagnostic. Controls do not claim execution coverage of
all 39 variants or global vanilla parity.

Reseal direct/reverse lineage only for this owner/consumer; validate build, full
workspace, all-targets Clippy with warnings/unfulfilled expectations as errors,
fmt, strict Rustdoc, V1/V5/V15/V26 and reverse lineage. Heavy commands run
sequentially under 12 GiB, zero swap and one Cargo job. Preserve commands,
source/hashes and UTC, and unrelated source.

## Diagnostic catalog migration (ADR-0133)

Batch `batch6` (ADR-0133): the diagnostics of this unit (math arguments, delimiters, `scripts`/`limits`/`sqrt`/`root`/`floor`/`ceil`/`norm`/`bar` arity, unknown math variables and their hints, symbol deprecation warnings) are keyed messages, with the vanilla English text measured on the pinned binary; the deprecation text of a symbol is carried as `External`. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.


## Value-cast parity (2026-12-04)

**Measurement.** Base `01_core/src/compiler/eval/math/delimiters.rs:9-53` rejected content, but a math argument such as `delim: paren.l` reaches the cast as symbol content. Vanilla `lab/typst-original/crates/typst-library/src/math/matrix.rs:45,104,250` (`DelimiterPair`) accepts the symbol. Probe: `$ mat(delim: paren.l, 1) $` — vanilla ok, crystalline `expected array, none, symbol, or string, found content`.

Provenance: base commit `9191afc6d`; probes compiled with the pinned vanilla `lab/typst-original/target/release/typst` and the baseline crystalline binary `/dev/shm/pkgA/typst-base`, as listed in `/dev/shm/pkgA/sections.tsv` (upstream suite sections that only crystalline rejects).

**Decided behavior.** Symbol content is read as the symbol it came from.

Approved on 2026-12-04 (“Erros só do cristalino”): vanilla-parity correction of value casts.

## Option contents (2026-12-11)

**Measurement.** Base `78f9e14b2` (clean tree; release binary SHA-256 `e49163fec05716aed994ea59c5e09f490a0249ee6270f40f051896daa51d4c14`) against the pinned vanilla `a6dcd82927b2a44bb089bc9151e29566e84e7d5a` (`lab/parity/vanilla.json`), 2026-12-11. The `vec(..)` of a formula had a second copy of the permissive delimiter mapping (`delimiters.rs:9-197`).

**Decided behavior.** This section replaces the local delimiter parsers: `apply_syntax_vec_option` reads `delim` through the shared `math_vec_delim` (`compiler/stdlib/structural/math/vector.md`). `parse_delim_val`, `parse_delim_char` and `parse_delim_str` leave this owner with their tests.

Approved on 2026-12-11 (“Continue com o próximo pacote de tekt-accepts”): vanilla-parity correction of option contents; reviewed and approved by the user on 2026-12-11 (“Sim, aprovo”).

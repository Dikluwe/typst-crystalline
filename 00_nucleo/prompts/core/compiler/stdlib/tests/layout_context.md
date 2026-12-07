# L0 — compiler/stdlib/tests/layout_context
Hash do Código: 55369565

**Layer:** L1 test-only
**Exclusive consumer:** `01_core/src/compiler/stdlib/tests/layout_context.rs`
**Governance:** ADR-0107, ADR-0129, ADR-0130.

## Contract

Own only the layout_context regression tests and their local fixtures/assertions. Use the private shared support fixtures. Preserve arguments, diagnostic messages, spans and language-level observations. Expectations must be independent of candidate output. Do not implement namespace behavior or transfer production contracts into this test consumer.

## Acceptance

Verify the owned behavior through local tests and its existing integrations.
Preserve public paths and observable results. Ownership, nucleus integrity and
lineage checks must remain valid; no unrelated consumer is authorized by this prompt.


## Ratified complete text size

### Evidence before decision

`lab/results/construction/diagnostics/text-argumentos-2026-10-17/before.json.gz`,
before-measurement.json.gz, morph-before-measurement.json.gz and audit.json
preserve HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, uncommitted working tree,
UTC, status/diffstat, sources/L0/binaries/argv and historical pin
`9f2b6e8715237cb086899a42873660fe744622e8`. named-em measures A at 0pt versus
24pt; affine 3pt versus 27pt; nested over 18pt measures 0pt versus 36pt. All six
Size/Color/body permutations are accepted by the pin and rejected by Tekt.
Positional set 18pt is ignored (12 versus 18pt). Pinned text/mod.rs:290,303,
924–930,1136–1142 and args.rs:178–247 establish typed search, named preference,
remaining body and composition. style_chain.rs:513–517 and constructor.rs:123
discard em; collapse at style_chain.rs:394–395,419–422 uses top-wins where size
needs a fold. Size/scope is observable language; Rust representation is an
internal choice. Infer no historical intent. Restoration, Raw, heading, math,
capture/show, duplicates/spans, zero/negative or metric failures can refute it.
The equality probe refuted comparing declared values: the pin returns true for
text(size:2em)[A] == text(size:24pt)[A]. Pinned StyledElem::eq at
content/mod.rs:779–782 compares child. That equality defect requires independent
correction; a complete size type does not close that axis.

### Ratification and limits

The human approved the complete-size package and its two public contracts in
manifest `771f5fd3d36545eb4b4fb7f0c0f2c91061470d1f010fc9a887b001a636d8feba`.
Require implementation and S1–S16 tests under 12 GiB/zero swap; no release/merge/
push. Reseal only after implementation and a valid graph. RG1 remains independent.

### Exclusive test-adapter responsibility

Change only test fixtures/adapters from Style::Size(Pt) to Size(absolute Length)
and StyleDelta.size expectations to Option<Length>. Preserve language observations
and existing functional contracts; never replace correct geometry with snapshots
of the new representation.

## Diagnostic catalog migration (ADR-0133)

Batch `batch4`: the tests of this owner read the diagnostics of `panic`, `assert` and the other migrated stdlib functions through `described`, and assert their key and arguments instead of their text. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Layout feature parity (2026-12-06)

**Measurement.** `measure` now accepts `width` and `height` (`lab/typst-original/crates/typst-library/src/layout/measure.rs:62-75`).

**Decided behavior.** `p222_extract_measure_body_named_arg_rejeita` (`01_core/src/compiler/stdlib/tests/layout_context.rs:247`) asserts that `width` and `height` are accepted and that an unknown name such as `depth` is still rejected.

Provenance: base commit `66d17ba83` plus the uncommitted layout feature parity package (working tree of 2026-12-06); upstream sections compiled with the standard test preamble against the pinned vanilla `lab/typst-original/target/release/typst` and the crystalline release product binary built from that working tree.

Approved on 2026-12-06 (“Seguir sem fase”): vanilla-parity correction of layout features without a pipeline phase change.

## Balanced columns parity (2026-12-07)

Measured from base `fc94ba378` (clean tree) against the pinned oracle `lab/typst-original/target/release/typst`, with the uncommitted working tree of this package (changed files listed in the package report) on 2026-12-07. Tests `balanced_columns_args_preservam_balanced_e_separator` and
`balanced_columns_args_rejeitam_tipos_invalidos`
(`01_core/src/compiler/stdlib/tests/layout_context.rs:123,159`) pin the new `columns` arguments, their
defaults and their keyed type errors; they failed before the constructor change and pass after it.

Approved on 2026-12-07 (“Sim, continuar”): vanilla-parity feature — balanced columns.

## Floating placement parity (2026-12-07)

**Measurement.** Vanilla checks parent scope against the effective `float` at layout (`lab/typst-original/crates/typst-layout/src/flow/collect.rs:316-322`); a `place(scope: "parent")` value is no error until laid out.

**Decided behavior.** `p223_native_place_parent_sem_float_rejeita` becomes `p223_native_place_parent_sem_float_adia_validacao_ao_layout`: the constructor accepts the call. This replaces the expectation that the constructor fails (DEBT-37 decision 3 option α); the error now comes from layout (`00_nucleo/prompts/core/compiler/layout/place.md`, same section).

Provenance: base commit `1932bf904` (clean tree) plus the uncommitted working tree of this package (2026-12-07; files listed by `git diff HEAD --stat`). Upstream sections were compiled with the standard test preamble and `--root lab/typst-original/tests` against the pinned vanilla `lab/typst-original/target/release/typst` and the crystalline release product binary built from the base commit and from this working tree; the scratch sections ran from a temporary directory under `lab/typst-original/tests`, removed afterwards.

Approved on 2026-12-07 (“Sim, continuar”): vanilla-parity correction of floating placement without a pipeline phase change.

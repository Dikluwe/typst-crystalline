# L0 — core/compiler/stdlib/structural/math_accent_tests
Hash do Código: 499ac79e

Layer: L1 (test-only)
Exclusive consumer: `01_core/src/compiler/stdlib/structural/math_accent_tests.rs`

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/content/symbol-identity.toml sha256:5060f0989415e92d54eab2a82afd84ba11472aef635d15830f9fb6ee3469aea9


## Evidence and classification

The consumer's `@prompt` at `01_core/src/compiler/stdlib/structural/math_accent_tests.rs:2` establishes this exclusive ownership. Implementation inspection is not a new bilateral parity measurement; original historical qualifications remain in `lab/results/construction/diagnostics/sanitization-parser-stdlib-history.md`.

## Test obligations

Exercise the actual published math.accent API: binding, positionals, casts, accent normalization, size, dotless, named/duplicate arguments, bare routes and symbolic wrappers. Verify MathAccent identity, repr, carrier contents, equality and attributable diagnostics. No harness classifier, score or external artifact; no productive implementation ownership.

## Limits

Preserve existing public observations and metadata. This owner authorizes the bounded test-only finder correction below; it does not authorize productive logic, signature, default, pipeline-phase or compatibility changes. Respect exclusive ownership and pinned shared claims under ADR-0107, ADR-0108, ADR-0109, ADR-0127, ADR-0129 and ADR-0130.


## Closed decision coverage

### Measurement before decision

At HEAD `91ea6ee91105b97b1aedf172e34780dddde14c94`, the source/owner hashes
and exact inspection state are in
`lab/results/v16-corrections-2026-10-19/batch-f/agents/encoding/read-only-audit.json`.
The baseline binary build and UTC-stamped bilateral commands/output are retained
in `lab/results/v16-corrections-2026-10-19/batch-f/agents/encoding/baseline-enabled-probes.json`;
the separate HTML textual projection receipt is `baseline-html-projection.json`
in that directory. The initial feature-disabled HTML run is setup evidence only.
The oracle is pinned to commit `bd5ebec285505889e8ff1d4f68804ab147a699f3`,
tree `cac836c07e4dec2a89219370428292393a3216b5`, binary SHA-256
`9b2373155e9c05bbb0daf5755bf4be88a11e64bd6b4f8b376648fa27303373b9`.
These observations do not infer upstream intent or certify unrelated parity.

`math_accent_tests.rs` currently finds MathAccent only at the root or through
Equation, Styled, MathDelimited, Sequence and MathSequence. Existing actual eval
fixtures exercise published bare/qualified forms and cascades. Missing targets
panic in the caller; this is an observation boundary, not productive traversal.

### Decision and acceptance

Keep exactly those traversal routes and first matching sequence order. Explicitly
name every other Content variant as outside this fixture observer, including
Source/ShowRecipe/Located/Realized and semantic containers; do not widen descent
to an unrelated nested target. Tests exercise actual existing source routes,
ordered competing targets, absence and a Strong container hiding a target. Future
Content variants require a new local exhaustive decision under test compilation.
All old expected morphology/fields/errors remain intact. A concrete supported
fixture returning an opaque wrapper with the intended target would refute this
boundary and require fresh evidence before adding that route. This is internal
ADR-0127 continuous flow; no productive behavior or broader parity claim.


## Fallible Source and file-registration integration

Human approval on 2026-10-22 is retained in
`lab/results/panic-elimination-2026-10-22/source-contract-approval.json`;
its review SHA-256 is `2c879e8afa66721a8952dc8b9e7cf3c92dce58bf91aae5e28da5d603f5aa4d42`.
Source::{new,new_with_parser,detached,detached_with_parser} now return the existing
SourceResult<Source>; SystemWorld::register_file returns FileResult<FileId>.
Preserve this unit's successful content/id/span/order/diagnostic behavior while
propagating construction/registration failures through its existing error channel.
A tuple-returning entry returns its error in the existing result component and
retains already accumulated warnings. A synthetic source slot stores a failed
construction as FileResult rather than inventing a Source. Test-only fixture
helpers must explicitly require their valid construction/registration result;
all previous substantive assertions remain. No productive unwrap/expect, panic
catch, default Source, identity reuse or silent error is permitted for this migration.
This clause supersedes only the old infallible return/panic expectations for the
five approved APIs; it does not authorize unrelated signatures, fields, phases
or broadening/loss of existing diagnostics or negative controls.


## Approved batch E integration

Measurement: pre-E inputs and bilateral reflection in
`lab/results/symbol-identity-2026-10-23/{baseline.json,before/receipt.json,additional/receipt.json}`.
The owner approved the native Symbol declaration on 2026-10-23.
Apply the pinned Symbol claims in this consumer’s existing exhaustive projections and match arms.
Preserve the existing unit responsibility and all other variants/effects; no public contract beyond the approved Content addition or phase move.

## Diagnostic catalog migration (ADR-0133)

Batch `batch3` (ADR-0133): the diagnostics reported through this unit are keyed messages, so its tests assert the key and arguments through `described` (or the rendered text where a legacy path still reports text) instead of reading `.message`. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

Batch `batch6` (ADR-0133): the tests of this unit assert the keyed messages (`Key(args)`) of the eval `bindings`, `call_dispatch` and `math` migration instead of their former English text; no production message of this unit changed. The test doubles of this owner follow the new `FileError::NotFound(path)` and keyed `World` signatures of ADR-0133; no production message of this owner changed. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

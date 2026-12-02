# L0 — stdlib/foundations/float
Hash do Código: 9862c107

**Historical baseline:** ratified vanilla `a51e02804`; this is not the current parity target.

Layer: L1
Exclusive consumer: `01_core/src/compiler/stdlib/foundations/float.rs`

## Evidence and classification

`01_core/src/compiler/stdlib/foundations/float.rs:20`, `01_core/src/compiler/stdlib/foundations/float.rs:59`, `01_core/src/compiler/stdlib/foundations/float.rs:100` identifies the current ownership boundary. This inspection is not a new bilateral parity measurement or proof of upstream intent. Historical decision evidence retains its original snapshot qualifications in `lab/results/construction/diagnostics/sanitization-parser-stdlib-history.md`.

## Contract and ownership

Own the closed float field/method dispatch and the shared pure native formulas. The constructor belongs to `00_nucleo/prompts/core/compiler/stdlib/foundations/cast.md`. Preserve constants `float.inf` (positive infinity, repr `float.inf`) and `float.nan` (NaN, repr `float.nan`, not equal to itself); these are values, not functions.

Static functions have the short public names/reprs `is-infinite`, `is-nan`, `signum`, `from-bytes` and `to-bytes`. Float/Int is the parameter cast for self; do not use the constructor's broader cast. is-infinite is true only for either infinity; finite values, ±0 and NaN are false. is-nan is true only for NaN. signum returns Float +1 for positives and +0, -1 for negatives and -0, and NaN for NaN. Preserve Int.signum's separate Int result.

from-bytes requires Bytes and optional endian ("little" default or "big"). Four bytes decode binary32 and promote to binary64; eight decode binary64, preserving encoded infinities, NaN, subnormals and signed zero. Other lengths fail `bytes must have a length of 4 or 8`. to-bytes accepts self, endian and u32 size (default 8, only 4/8 valid), returns Bytes, never Array. Size 4 rounds to binary32 with its underflow/overflow/subnormal/signed-zero behavior; size 8 preserves binary64. Invalid u32 size fails `size must be either 4 or 8`.

Bound Float calls insert the receiver exactly once and delegate to the same native. Float.from-bytes must reject the injected Float as Bytes (`expected bytes, found float`); Bytes acquires no from-bytes method. Static coercion must not give Float methods to Int. Uncalled bound extraction remains `cannot access fields on type float` at the field name. With occurrence carriers, prepend one positional receiver whose span/value_span are detached, retain every original occurrence/order/origin, and rebuild using Args::from_occurrences; absent occurrence carriers use Args::from_parts. Preserve the aggregate diagnostic anchor; never invent lexical origins for a supplied f64.

For signum/from-bytes/to-bytes, evaluate arguments once; consume required self/bytes, then endian, then size where applicable, then reject the first causal leftover. Missing positional is `missing argument: self` or `missing argument: bytes` on the whole call. Required supplied only by name reports `the argument \`self\` is positional` / `the argument \`bytes\` is positional` on the complete named occurrence with the corresponding `try removing \`self:\`` / `try removing \`bytes:\`` hint. Cast errors use value_span: `expected float, found <type>`, `expected bytes, found <type>`; endian rejects invalid strings with `expected "big" or "little"`, other types add `, found <type>`. Size casts precede domain validation: `expected integer, found <type>`, `number must be at least zero`, `number too large`. Extra positional uses `unexpected argument`; unconsumed named uses `unexpected argument: <name>` at the full occurrence. Length/size domain errors use the whole call.

Keep alias/With behavior based on resolved native identity, causal spread order and duplicate-named handling. Do not read source, recompute offsets, discard known origins, introduce reflection, registry fallback, dynamic dispatch or a second formula/parser. Exact IEEE bytes are observable results of these APIs, not a requirement to copy upstream internal representation.

Predicates retain their established closed arity/named validation and aggregate Args.span diagnostics; do not apply the later conversion-native parser to them implicitly.

## Acceptance

Preserve the specified syntax, semantics, morphology, errors/hints/spans, defaults and public identities, with no productive-code change. Preserve pinned shared claims and the exclusive owner boundary under ADR-0107, ADR-0108, ADR-0109, ADR-0127, ADR-0129 and ADR-0130. Historical evidence does not establish parity against a newer snapshot.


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

## Diagnostic catalog migration (ADR-0133)

The error and hint messages built in `foundations/float.rs` are keyed messages (`SourceDiagnostic::error_key`, `with_hint_key`) instead of hardcoded text. Their English text is the pinned vanilla text for the same situation, kept in the L2 catalog (`02_shell/locales`), with a Portuguese translation; keys with no vanilla counterpart are documented `Crystalline-only:` on the key. Text that comes from outside the compiler is carried as `MessageArg::External`. Tests assert the key and arguments. The test doubles of this owner follow the new `FileError::NotFound(path)` and keyed `World` signatures of ADR-0133; no production message of this owner changed. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

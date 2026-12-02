# L0 — stdlib/calc/abs
Hash do Código: a581f2fc

## Evidence before specification

L1 exclusive consumer: `01_core/src/compiler/stdlib/calc/abs.rs`; former implementation at calc.rs:133-255. The clean HEAD `d9e851a850c66905bdb0c3ea4b155a6f36881106` and `lab/results/construction/diagnostics/atomizacao-calc-2026-09-30-before.json.gz` preserve hashes/time/state before extracting algorithms by behavior. Static module composition remains in `00_nucleo/prompts/core/compiler/stdlib/calc.md`; this owner exclusively implements its declared consumer, without transferring composition ownership. Extraction changes no public signature/module function/phase/result/error policy and introduces no I/O or mutable globals. Preserve L1/calc tests, build and crystalline-lint with correct 1:1 lineage; no performance gain is inferred.

Historical probes against `9f2b6e8715237cb086899a42873660fe744622e8` retain their original snapshot limits and do not certify later pins. The October reference was `bd5ebec285505889e8ff1d4f68804ab147a699f3`. Read `lab/parity/vanilla.json` for new comparisons. Language semantics, syntax, morphology and observable diagnostics govern acceptance; enum/match/algorithm structure is mechanics. Source inspection is not inferred upstream intent.

`lab/results/construction/diagnostics/tekt-v16-abs-2026-10-17/` before.json.gz/before-measurement.json.gz/supplement-before-measurement.json.gz preserve HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, dirty tree/UTC/status/diffstat/sources/L0/binaries/argv. Oracle binary SHA `7fa91e57df43593beef70967898d776d69c8f593b1f324ccb552290821c171ea`;36 initial+3 supplement pairs include37 valid abs witnesses matching measured results/exit/messages/hints. Two literal -9223372036854775808 cases are pre-abs construction/negation debt (vanilla ops.rs:116-133 rejects, Tekt observes Float); int.min overflow occurs before extras, including With. Pinned foundations/calc.rs:143-164 and local abs.rs:65-69 support admitted types and formatter boundary; frozen Par/Box SARIF flags wildcard delegation, not necessarily neutral default.

## Exclusive contract

Implement calc.abs with causal argument/span priority as specified below. Int uses checked_abs, Float/Decimal retain kind, dimensional values obey their magnitude restrictions. Preserve type/positional errors/hints, return kind, spans, extras boundary, signed zero and mixed-Length behavior. No runtime coercion/formula/API/default/phase change.

Exhaustively enumerate Value in diagnostic-name match: Str→string, Bool→boolean, other 37 current variants→canonical type_name. This intentional V19 group shares vocabulary policy even for types admitted earlier; it does not expand numerical admission or mean one executed arm proves every alternative. Future Value requires compile classification. No V16 allow/expect or lint relaxation.

### Value and diagnostic precedence

Process the first positional value before rejecting leftovers. Int uses checked_abs, with overflow `the result is too large`; Float/Decimal keep their kind. Angle/Ratio/Fraction take scalar magnitude in the same kind, without context resolution or angle normalization. Length is supported only when its absolute or em component is zero; otherwise `cannot take absolute value of this length`, including same-sign mixed lengths. Abs does not use guard_float: constructed scalar NaN/infinities follow the local magnitude rule. Divergent construction of dimensional non-finites is not a parity witness.

Content/LocatedContent and all unsupported types fail with `expected integer, float, length, angle, ratio, fraction, or decimal, found TYPE`; String/Bool use string/boolean, with current long names for the other types. No numeric-string or content coercion. Value failures use only the first positional occurrence's value_span, including detached; never substitute args.span, occurrence.span, text search or a function-name position.

Without a positional, select the first named value occurrence even after another named: `the argument `value` is positional`, on its complete argument span, with the single hint `try removing `value:``. Otherwise `missing argument: value` uses the supplied args.span. After a valid positional, exclude only that occurrence and reject the first remaining occurrence in joint causal order: `unexpected argument` or `unexpected argument: NAME`, on its argument span. Synthetic None origins use positional-before-named views and detached individual spans. Preserve duplicate/order coherence; do not mutate Args. Eager argument-expression failures still precede native entry. Outer traces remain a dispatcher responsibility; no native trace/hints are added except the positional-name hint.

## Acceptance and limits

Structural RED is current future-variant acceptance versus desired E0004; current control compiles. Do not fabricate functional RED for runtime-preserving policy cleanup. Use isolated rustc probe with extracted productive bodies/minimal payloads outside Cargo target, preservation tests for aliases/generic names/error-before-extras/numeric-dimensional values and repeat 39 pairs separating two literal debts. Full build/suite/Clippy/Rustdoc/four indexes/fmt/diff/bidirectional lineage/differential SARIF, restricted owner-consumer reseal after valid graph; global gate remains open for other V16. Heavy commands sequential 12GiB/High10GiB/swap 0/jobs1. Preserve protected TS1/RG1 manifests/candidates/sources; they are excluded.

## Diagnostic catalog migration (ADR-0133)

The error and hint messages built in `calc/abs.rs` are keyed messages (`SourceDiagnostic::error_key`, `with_hint_key`) instead of hardcoded text. Their English text is the pinned vanilla text for the same situation, kept in the L2 catalog (`02_shell/locales`), with a Portuguese translation; keys with no vanilla counterpart are documented `Crystalline-only:` on the key. Text that comes from outside the compiler is carried as `MessageArg::External`. Tests assert the key and arguments. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

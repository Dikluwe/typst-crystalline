# L0 — stdlib/foundations/cast
Hash do Código: 6170e4d2

Layer: L1
Exclusive consumer: `01_core/src/compiler/stdlib/foundations/cast.rs`

## Evidence and classification

`01_core/src/compiler/stdlib/foundations/cast.rs:27` (pub fn native_int); `01_core/src/compiler/stdlib/foundations/cast.rs:126` (pub fn native_float); `01_core/src/compiler/stdlib/foundations/cast.rs:151` (pub fn native_range) identifies the current owner and its local entrypoints. This is implementation inspection, not a new bilateral parity measurement or an inference of upstream intent. The historical decision evidence and its original snapshot qualifications are retained in `lab/results/construction/diagnostics/sanitization-parser-stdlib-history.md`.

## Contract and ownership

Own int/float/range/bytes/datetime/symbol constructors, not registry discovery or instance methods. Preserve current native ABIs and diagnostic ordering.

int accepts Int, Bool, Float, Decimal and String; Float/Decimal truncate toward zero and reject overflow. Explicit base is string-only and must be 2..36. float accepts Float, Int and parseable String. range preserves start/end, inclusive and step defaults; incompatible direction yields empty, zero step fails `number must not be zero`, and terminal overflow must not loop.

bytes accepts UTF-8 String, Bytes and Array of integer octets 0..255, not Int. The old bytes((0xFF,)) rejection example contradicts its allowed range and must not be treated as the contract: preserve 255 acceptance; the discrepancy is archived.

datetime takes year/month/day/hour/minute/second named components, requiring a complete date, complete time or both; preserve validation order, limits and literal diagnostics. Calendar operations remain with the Datetime entity and static fields with its child stdlib owner.

symbol variants are strings of exactly one extended grapheme cluster or (modifiers,value) arrays. Preserve complete Unicode strings, including ZWJ, selectors, tone modifiers and flags. Reject empty/multiple graphemes with `invalid variant value: REPR` and `variant value must be exactly one grapheme cluster`. Never truncate through chars().next().

## Acceptance

Preserve the specified language semantics, syntax, morphology, diagnostics, spans, defaults and public identities. Do not change signatures, compatibility, feature defaults or phase ownership through this documentary revision. Shared pinned claims remain authoritative; this prompt owns only its exclusive consumer. Architectural decisions follow ADR-0107, ADR-0108, ADR-0109, ADR-0127, ADR-0129 and ADR-0130.

## Methods and dates package

`range` reports `expected integer, found T`, `missing argument: end` and `unexpected argument`, as the language does.

Approved on 2026-11-25 (“Aprovo A–D”): `00_nucleo/diagnostics/methods-dates-package-2026-11-25.pt-BR.md`.

## Upstream suite panics

`range` stops before a step would overflow `int`; `range(2, 3, step: int.max)` is `(2,)`.

Requested on 2026-11-26 (“Corrigir os panics”): `00_nucleo/diagnostics/upstream-suite-panics-2026-11-26.pt-BR.md`.

## Math calls package

`int()` and `float()` without a value fail with `missing argument: value`, and with more than one positional value with `unexpected argument`, as the language says, at the span of the call arguments.

Approved on 2026-12-01 (“Aprovo A–D”): `00_nucleo/diagnostics/math-calls-package-2026-12-01.pt-BR.md`.

## Contracts

Pilot of the proposed Tekt ADR-0006 (domain contracts in L0), requested on 2026-12-01 (“Vamos testar isso no typst tekt antes de entrar para o tekt”): `00_nucleo/diagnostics/domain-contracts-pilot-2026-12-01.pt-BR.md`. Each clause names its source. `reference` clauses were measured against the pinned vanilla (`lab/parity/vanilla.json`: commit `a6dcd829`, binary SHA-256 `e36333ee`) with 83 probes on 2026-12-01 (`cast-probe.json`, SHA-256 prefix `c08e941742f49721`, session scratchpad). `domain` clauses are mathematical invariants of the conversion. `{type}` is the language's type name (`integer`, `boolean`, `float`, `decimal`, `string`, `length`, `ratio`, …); `{name}` and `{base}` are the given name and base. Diagnostic spans are not formalized here. `rejects_order` gives the order in which rejections are checked, measured with further probes on 2026-12-01; leftover arguments are reported in source order. The float bound is the open interval of the reference source (`convert_float_to_int`, `f <= i64::MIN as f64 - 1.0 || f >= i64::MAX as f64 + 1.0`): the float −2^63 is rejected because an f64 cannot tell it from a smaller literal.

### `int(value, base: auto)`

```toml
[[contract]]
operation = "int"

[[contract.requires]]
id = "arity"
source = "reference"
predicate = "len(positional) == 1 ∧ named ⊆ {base}"

[[contract.rejects]]
id = "missing"
source = "reference"
when = "len(positional) == 0"
error = "missing argument: value"

[[contract.rejects]]
id = "extra"
source = "reference"
when = "len(positional) > 1"
error = "unexpected argument"

[[contract.rejects]]
id = "positional-named"
source = "reference"
when = "name == value"
error = "the argument `value` is positional"
hints = ["try removing `value:`"]

[[contract.rejects]]
id = "unknown-named"
source = "reference"
when = "name ∉ {base, value}"
error = "unexpected argument: {name}"

[[contract.requires]]
id = "value-type"
source = "reference"
predicate = "value: {v: Value | type(v) ∈ {integer, boolean, float, decimal, string}}"

[[contract.rejects]]
id = "value-type"
source = "reference"
error = "expected integer, boolean, float, decimal, or string, found {type}"

[[contract.ensures]]
id = "integer"
source = "domain"
predicate = "type(value) == integer ⇒ result == value"

[[contract.ensures]]
id = "boolean"
source = "reference"
predicate = "type(value) == boolean ⇒ result == (value ? 1 : 0)"

[[contract.ensures]]
id = "float-truncates"
source = "reference"
predicate = "(type(value) == float ∧ -2^63 < value < 2^63 ⇒ result == trunc(value)) ∧ (type(value) == decimal ∧ trunc(value) ∈ [i64.min, i64.max] ⇒ result == trunc(value))"

[[contract.ensures]]
id = "float-nan"
source = "reference"
predicate = "type(value) == float ∧ is_nan(value) ⇒ result == 0"

[[contract.rejects]]
id = "float-range"
source = "reference"
when = "(type(value) == float ∧ ¬(-2^63 < value < 2^63)) ∨ (type(value) == decimal ∧ trunc(value) ∉ [i64.min, i64.max])"
error = "number too large"

[[contract.requires]]
id = "base"
source = "reference"
predicate = "base ≠ auto ⇒ type(base) == integer ∧ type(value) == string ∧ base ∈ [2, 36]"

[[contract.rejects]]
id = "base-type"
source = "reference"
when = "base ≠ auto ∧ type(base) ≠ integer"
error = "expected integer, found {type}"

[[contract.rejects]]
id = "base-on-non-string"
source = "reference"
when = "base ≠ auto ∧ type(value) ≠ string"
error = "base is only supported for strings"

[[contract.rejects]]
id = "base-range"
source = "reference"
when = "base ∉ [2, 36]"
error = "base must be between 2 and 36"

[[contract.ensures]]
id = "string-grammar"
source = "reference"
predicate = "type(value) == string ⇒ value matches ^[+\\-−]?[0-9A-Za-z]+$ with every digit < base (10 when auto)"

[[contract.ensures]]
id = "string-value"
source = "domain"
predicate = "type(value) == string ∧ accepted(value) ⇒ result == sign(value) × digits(value) in base"

[[contract.rejects]]
id = "string-empty"
source = "reference"
when = "value == \"\""
error = "string must not be empty"

[[contract.rejects]]
id = "string-digits"
source = "reference"
when = "base == auto ∧ ¬ grammar(value)"
error = "string contains invalid digits"

[[contract.rejects]]
id = "string-digits-base"
source = "reference"
when = "base ≠ auto ∧ ¬ grammar(value, base)"
error = "string contains invalid digits for a base {base} integer"

[[contract.rejects]]
id = "string-too-large"
source = "reference"
when = "grammar(value) ∧ number(value) > i64.max"
error = "integer value is too large"
hints = ["value does not fit into a signed 64-bit integer", "try using a floating point number"]

[[contract.rejects]]
id = "string-too-small"
source = "reference"
when = "grammar(value) ∧ number(value) < i64.min"
error = "integer value is too small"
hints = ["value does not fit into a signed 64-bit integer", "try using a floating point number"]

[[contract.ensures]]
id = "round-trip"
source = "domain"
predicate = "∀ n: integer. int(str(n)) == n"

[contract.rejects_order]
source = "reference"
sequence = ["positional-named", "missing", "value-type", "base-type", "extra | unknown-named (source order)", "base-on-non-string", "base-range", "string-empty", "string-digits | string-digits-base", "string-too-large | string-too-small", "float-range"]

[contract.modifies]
state = []

[contract.free]
aspects = ["parsing algorithm", "intermediate representations"]
```

### `float(value)`

```toml
[[contract]]
operation = "float"

[[contract.requires]]
id = "arity"
source = "reference"
predicate = "len(positional) == 1 ∧ named == ∅"

[[contract.rejects]]
id = "missing"
source = "reference"
when = "len(positional) == 0"
error = "missing argument: value"

[[contract.rejects]]
id = "extra"
source = "reference"
when = "len(positional) > 1"
error = "unexpected argument"

[[contract.rejects]]
id = "positional-named"
source = "reference"
when = "name == value"
error = "the argument `value` is positional"
hints = ["try removing `value:`"]

[[contract.rejects]]
id = "unknown-named"
source = "reference"
when = "name ∉ {value}"
error = "unexpected argument: {name}"

[[contract.requires]]
id = "value-type"
source = "reference"
predicate = "value: {v: Value | type(v) ∈ {float, boolean, integer, decimal, ratio, string}}"

[[contract.rejects]]
id = "value-type"
source = "reference"
error = "expected float, boolean, integer, decimal, ratio, or string, found {type}"

[[contract.ensures]]
id = "float"
source = "domain"
predicate = "type(value) == float ⇒ result == value"

[[contract.ensures]]
id = "integer"
source = "domain"
predicate = "type(value) == integer ⇒ result == nearest_f64(value)"

[[contract.ensures]]
id = "boolean"
source = "reference"
predicate = "type(value) == boolean ⇒ result == (value ? 1.0 : 0.0)"

[[contract.ensures]]
id = "decimal"
source = "domain"
predicate = "type(value) == decimal ⇒ result == nearest_f64(value)"

[[contract.ensures]]
id = "ratio"
source = "reference"
predicate = "type(value) == ratio ⇒ result == value / 100%"

[[contract.ensures]]
id = "string"
source = "reference"
predicate = "type(value) == string ∧ value, with a leading U+2212 read as '-', parses as a Rust f64 (including inf, -inf, nan in any case) ⇒ result == that f64"

[[contract.rejects]]
id = "string"
source = "reference"
when = "type(value) == string ∧ ¬ parses(value)"
error = "invalid float: {value}"

[[contract.ensures]]
id = "round-trip"
source = "domain"
predicate = "∀ x: float. finite(x) ⇒ float(str(x)) == x"

[contract.rejects_order]
source = "reference"
sequence = ["positional-named", "missing", "value-type", "extra | unknown-named (source order)", "string"]

[contract.modifies]
state = []

[contract.free]
aspects = ["parsing algorithm"]
```

### `range(start: 0, end, step: 1)`

```toml
[[contract]]
operation = "range"

[[contract.requires]]
id = "integers"
source = "reference"
predicate = "start, end, step: integer ∧ inclusive: boolean"

[[contract.rejects]]
id = "integers"
source = "reference"
error = "expected integer, found {type}"

[[contract.rejects]]
id = "missing"
source = "reference"
when = "no positional"
error = "missing argument: end"

[[contract.rejects]]
id = "extra"
source = "reference"
when = "len(positional) > 2"
error = "unexpected argument"

[[contract.rejects]]
id = "inclusive-type"
source = "reference"
when = "type(inclusive) ≠ boolean"
error = "expected boolean, found {type}"

[[contract.rejects]]
id = "positional-named"
source = "reference"
when = "name ∈ {start, end}"
error = "the argument `{name}` is positional"
hints = ["try removing `{name}:`"]

[[contract.rejects]]
id = "unknown-named"
source = "reference"
when = "name ∉ {step, inclusive, start, end}"
error = "unexpected argument: {name}"

[[contract.rejects]]
id = "zero-step"
source = "reference"
when = "step == 0"
error = "number must not be zero"

[[contract.ensures]]
id = "progression"
source = "domain"
predicate = "result == [start + k×step | k ∈ ℕ, start + k×step from start (inclusive) toward end in the direction of step, end included iff inclusive]"

[[contract.ensures]]
id = "no-overflow"
source = "domain"
predicate = "the progression stops before a step would leave i64"

[contract.rejects_order]
source = "reference"
sequence = ["positional-named", "missing", "integers (start, end)", "inclusive-type", "integers (step)", "zero-step", "extra | unknown-named (source order)"]

[contract.modifies]
state = []

[contract.free]
aspects = ["iteration strategy"]
```

## Domain contracts pilot (phase 2)

`int`, `float` and `range` realize the clauses of `## Contracts`. Rejections follow `rejects_order`. The contract tests live in this module (`contract_domain_properties`, one property per `domain` clause) and in the CLI module `domain_contracts_pilot` (one case per `reference` probe).

Approved on 2026-12-01 (“Aprovo A–C”): `00_nucleo/diagnostics/domain-contracts-pilot-2026-12-01.pt-BR.md`.

## Diagnostic catalog package (ADR-0133)

`int`, `float` and `range` emit keyed diagnostics instead of English literals: each `error` text of `## Contracts` is now the `en` rendering of a `MessageKey` (`MissingArgument`, `UnexpectedArgument`, `UnexpectedNamedArgument`, `PositionalNamed` with the hint `TryRemovingName`, `ExpectedFound` with `Types` and `Type` arguments, `IntegerTooLarge` and `IntegerTooSmall` with the hints `ValueDoesNotFitI64` and `TryUsingFloat`, `StringMustNotBeEmpty`, `StringInvalidDigits`, `StringInvalidDigitsBase`, `BaseOnlyForStrings`, `BaseOutOfRange`, `NumberTooLarge`, `InvalidFloat`, `NumberMustNotBeZero`). The English rendering is byte-identical to the previous literals. `bytes`, `datetime` and `symbol` keep their literals and are migrated later.

Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Diagnostic catalog migration (ADR-0133)

The error and hint messages built in `foundations/cast.rs` are keyed messages (`SourceDiagnostic::error_key`, `with_hint_key`) instead of hardcoded text. Their English text is the pinned vanilla text for the same situation, kept in the L2 catalog (`02_shell/locales`), with a Portuguese translation; keys with no vanilla counterpart are documented `Crystalline-only:` on the key. Text that comes from outside the compiler is carried as `MessageArg::External`. Tests assert the key and arguments. The test doubles of this owner follow the new `FileError::NotFound(path)` and keyed `World` signatures of ADR-0133; no production message of this owner changed. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.


## Value-cast parity (2026-12-04)

**Measurement.** Base `01_core/src/compiler/stdlib/foundations/cast.rs:548-586` read symbol variants only from strings. Vanilla `lab/typst-original/crates/typst-library/src/foundations/value.rs:634-638` casts a symbol to a string, so `symbol("m", ("method", sym.tilde))` is valid. Probe: suite `scripting/methods.typ:field-call-accent-*` failed with `expected string, found symbol`.

Provenance: base commit `9191afc6d`; probes compiled with the pinned vanilla `lab/typst-original/target/release/typst` and the baseline crystalline binary `/dev/shm/pkgA/typst-base`, as listed in `/dev/shm/pkgA/sections.tsv` (upstream suite sections that only crystalline rejects).

**Decided behavior.** A variant value or modifier may be a symbol; its current text is used.

Approved on 2026-12-04 (“Erros só do cristalino”): vanilla-parity correction of value casts.

## Script-evaluation parity (2026-12-05)

**Measurement.** Vanilla `float(str)` replaces every U+2212 before parsing (`lab/typst-original/crates/typst-library/src/foundations/float.rs:220-222`), so `float("31.4e\u{2212}1") == 3.14`. Crystalline (`01_core/src/compiler/stdlib/foundations/cast.rs:274-277`) only replaced a leading one (`foundations/float.typ:float-constructor`).

Provenance: base commit `9e1942291` (clean tree); probes compiled each upstream section with the pinned vanilla `lab/typst-original/target/release/typst` and with the crystalline release binary built from that commit (copy `cry0`), then with the binary built from the uncommitted working tree of this package; RED: every `script_evaluation_*` test expression fails on the base binary and holds on vanilla.

**Decided behavior.** Every U+2212 becomes `-` before parsing. RED-first test: `script_evaluation_float_minus_sign_in_exponent`.

Approved on 2026-12-05 (“Continue com os erros só do cristalino”): vanilla-parity correction of script evaluation.

## Invalid values at evaluation (2026-12-11)

**Measurement.** Base `bdda106e1` (clean tree; release binary equivalent to it, SHA-256 `ce26244fedc02976432a7ddcfa1687f5ba4a7137ffd57ea5c0b1322414fd88d8`) against the pinned vanilla `a6dcd82927b2a44bb089bc9151e29566e84e7d5a` (`lab/parity/vanilla.json`), 2026-12-11, comparing acceptance, message, hints and position. Of 43 `symbol(..)` calls 9 agreed: the base accepted invalid, repeated and default modifiers given twice, stopped at the first error and had no position. The pinned vanilla validates all variants together (`lab/typst-original/crates/typst-library/src/foundations/symbol.rs:219-312`).

**Decided behavior.** `symbol(..)` first casts every variant, returning the first wrong type or array length. It then validates them in order and returns all errors, each at its own argument: a value that is not one grapheme (`InvalidVariantValue`), a modifier that is not an identifier (`InvalidSymbolModifier`), a modifier repeated within a variant (`DuplicateVariantModifier` with the hint `ModifiersUnordered`), a second variant without modifiers (`DuplicateDefaultVariant`) and a set of modifiers already seen (`DuplicateVariant`, with the hint `VariantsOrderIrrelevant` when it was written in another order). A wrong value does not hide a wrong modifier of the same variant. A call without variants errs at the arguments.

**After.** With the uncommitted working tree of this package, 206 calls covering every owner of this package went from 51 to 153 agreeing with the pinned vanilla, 40 of these 43. In the pinned upstream suite (3,829 sections) 16 sections left the class accepted only by crystalline and `cite-no-bib` entered it, from 51 to 36; no other section changed class.

**Limits.** `calc.floor`, `calc.ceil` and `calc.trunc` still return the smallest integer for a float equal to it, which the pinned vanilla refuses although it is representable. Errors of a whole call are still reported at its arguments, and at no position for unknown named arguments of these functions.

Approved on 2026-12-11 (“Continue com o próximo pacote de tekt-accepts”): vanilla-parity correction of invalid values at evaluation; reviewed and approved by the user on 2026-12-11 (“Sim, aprovo”).

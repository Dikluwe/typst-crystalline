# L0 — stdlib/foundations/datetime
Hash do Código: 3a117938

**Baseline**: vanilla ratificado `a51e02804`

Layer: L1
Exclusive consumer: `01_core/src/compiler/stdlib/foundations/datetime.rs`

## Evidence and classification

`01_core/src/compiler/stdlib/foundations/datetime.rs:19` (type NativeResult = SourceResult<Value>;); `01_core/src/compiler/stdlib/foundations/datetime.rs:21` (pub fn datetime_type_fieldfield: &str) -> Option<Value> {); `01_core/src/compiler/stdlib/foundations/datetime.rs:37` (fn errorargs: &Args, message: impl Into<String>) -> Vec<SourceDiagnostic> {) identifies the current owner and its local entrypoints. This is implementation inspection, not a new bilateral parity measurement or an inference of upstream intent. The historical decision evidence and its original snapshot qualifications are retained in `lab/results/construction/diagnostics/sanitization-parser-stdlib-history.md`.

## Contract and ownership

Own datetime_type_field's closed static surface: today, display, year, month, weekday, day, hour, minute, second and ordinal. The constructor remains with `00_nucleo/prompts/core/compiler/stdlib/foundations/cast.md`; do not implement an unmeasured instance-field surface.

Each accessor takes only self:Datetime and returns Int or None when that component is absent. Delegate calendar rules to Datetime: weekday Monday=1 through Sunday=7; ordinal 1..365/366. display(self,pattern:auto) defaults to date [year]-[month]-[day], time [hour]:[minute]:[second], or both separated by one space. Custom patterns use the existing time description language; preserve description errors and `failed to format datetime (insufficient information)`.

today(offset:auto) uses injected World::today(None); integer offsets become hours, Duration preserves sub-hour precision. Reject invalid types, positional offset, unknown named/excess arguments; absence from World is `unable to get the current date`. No L1 clock or filesystem. Preserve the current World ABI without treating an old pending gate as a new signature change.

## Acceptance

Preserve the specified language semantics, syntax, morphology, diagnostics, spans, defaults and public identities. Do not change signatures, compatibility, feature defaults or phase ownership through this documentary revision. Shared pinned claims remain authoritative; this prompt owns only its exclusive consumer. Architectural decisions follow ADR-0107, ADR-0108, ADR-0109, ADR-0127, ADR-0129 and ADR-0130.

## Diagnostic catalog migration (ADR-0133)

The error and hint messages built in `foundations/datetime.rs` are keyed messages (`SourceDiagnostic::error_key`, `with_hint_key`) instead of hardcoded text. Their English text is the pinned vanilla text for the same situation, kept in the L2 catalog (`02_shell/locales`), with a Portuguese translation; keys with no vanilla counterpart are documented `Crystalline-only:` on the key. Text that comes from outside the compiler is carried as `MessageArg::External`. Tests assert the key and arguments. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Invalid values at evaluation (2026-12-11)

**Measurement.** Base `bdda106e1` (clean tree; release binary equivalent to it, SHA-256 `ce26244fedc02976432a7ddcfa1687f5ba4a7137ffd57ea5c0b1322414fd88d8`) against the pinned vanilla `a6dcd82927b2a44bb089bc9151e29566e84e7d5a` (`lab/parity/vanilla.json`), 2026-12-11, comparing acceptance, message, hints and position. `datetime.today(offset: 24)` was accepted. The pinned vanilla builds a fixed offset of whole seconds, which only exists below one day in either direction, and errs otherwise (`lab/typst-original/crates/typst-kit/src/datetime.rs:98-110`).

**Decided behavior.** An offset whose whole seconds reach 86,400 in either direction is `UnableToGetCurrentDate`, without asking the world. A wrong type is reported at the value.

Approved on 2026-12-11 (“Continue com o próximo pacote de tekt-accepts”): vanilla-parity correction of invalid values at evaluation; reviewed and approved by the user on 2026-12-11 (“Sim, aprovo”).

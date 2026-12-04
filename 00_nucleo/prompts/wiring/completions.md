# L0 — wiring/completions
Hash do Código: 4f8773a7

**Layer:** L4
**Exclusive consumer:** `04_wiring/src/completions.rs`

Pinned Tekt dependencies (canonical linter metadata):

```text
Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/wiring/cli-observables.toml sha256:e9d6623a18ffc35f36051b280d96a75a0e4c1bd1768361a3a50c98587c568aef
```

## Current evidence

- `04_wiring/src/completions.rs:11` — `run_completions`.

These are local source anchors, not a new upstream parity measurement.
Reproduce discovery with `rg -n "fn |struct |enum |mod |pub use" 04_wiring/src/completions.rs`.

## Owned contract

- Own run_completions only: pass the requested shell to the L2 generator and write unchanged script bytes to stdout.
- Success exits 0; output I/O failure exits 2. No new CLI parser, local template, filesystem artifact or completion policy belongs in wiring.

## Verification and boundary

Verify this unit through its existing family/CLI tests when validating behavior.
Ownership is strictly prompt-to-consumer 1:1 (ADR-0129); referenced owners do not share this prompt.
Preserve existing public contracts, defaults and pipeline phases. Referenced child owners govern their own implementations; dependencies do not create shared ownership.


## Checked stderr composition — authorized 2026-10-22

### Measured evidence

`lab/results/stderr-watch-errors-2026-10-22/agents/measurement/baseline.json` (SHA-256
`9c6da7587761dd242cddf07abcf512169ad45d4bde63e3040dc1577e02e67b15`)
retains exact HEAD, uncommitted source/archive, UTC, dirty stat and binary identity.
`lab/results/stderr-watch-errors-2026-10-22/agents/measurement/before/receipt.json` (SHA-256
`e49aa4458f4cb413995af35f8297ecf4fcafd20141cbdab41067fc7ed5b3895c`)
retains the real failed-sink and healthy controls before this correction. The
source map is `lab/results/stderr-watch-errors-2026-10-22/agents/stderr/audit.md`.
These observations precede the narrowly owned correction below; a panic is not
required behavior or evidence of upstream intent.

### Owned correction and acceptance

Change only private run_completions composition to `io::Result<ExitCode>`.
Preserve generated script and stdout bytes. Send the existing stdout-failure
message through the diagnostics owner's checked writer and propagate actual
stderr write/flush failure. Do not change shell/template selection or generation.

The existing pinned CLI-observables Nucleus governs shared output/exit obligations;
this owner does not redefine it. The user's explicit request authorizes replacing
stderr panic with exceptional operational exit 2. This changes private composition
only, without public signature/flag/default mode or eval/layout phase change
(ADR-0127). Retain healthy message bytes/order and all existing alerts/contracts.
Require measured RED→GREEN, healthy parity, tests, hashes and direct/reverse lineage;
no suppression or weakened assertion is authorized.

## Diagnostic catalog migration (ADR-0133)

`completions` reports `FailedToWriteCompletions` as a keyed error. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Message locale mode (ADR-0133 §3)

`run_completions` reads `CompletionsIntent::locale` for its write-error report. L4 only passes the value; it holds no locale state and no business logic. With `Locale::En` the output is unchanged.

Approved on 2026-12-03 (“Autorizo a criar um modo I18n”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

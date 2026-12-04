# L0 — stdlib/layout/pad — padding
Hash do Código: 550f26d6

Layer: L1
Exclusive consumer: `01_core/src/compiler/stdlib/layout/pad.rs`

## Evidence before decision

The uncommitted working tree captured in `lab/results/construction/diagnostics/atomizacao-stdlib-layout-2026-09-30-before.json.gz` contains this family's logic in `01_core/src/compiler/stdlib/layout.rs`; the complete L1 suite passed with 6401 tests and 2 ignored before extraction. This is structural measurement, not a benchmark or new bilateral vanilla parity evidence. Historical decisions, measurements and pin qualifications remain in `00_nucleo/prompts/core/compiler/stdlib/layout.md`.

## Language contract

pad preserves precedence specific side > axis > rest, absent sides and length validation; construct the same Content::pad.

Extraction preserves signatures, function identity, syntax, morphology, errors and validation precedence. The hub and registry continue to forward calls statically without duplicating algorithms. Preserve public contracts, default behavior and pipeline phase.

## Acceptance

The L1 suite and `crystalline-lint .` must remain regression-free. Parity is at the language level under ADR-0107/0108; mechanics may diverge. Preserve exclusive ownership under ADR-0129/0130.

## Diagnostic catalog migration (ADR-0133)

Batch `batch5`: `pad` reports `ExpectedFound` and `MissingArgument` as keyed messages. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.


## Value-cast parity (2026-12-04)

**Measurement.** Base `01_core/src/compiler/stdlib/layout/pad.rs:29-34` required the first positional argument to be the body, so `pad(10pt)[x]` and `pad(50%)[]` failed with `expected content, found length/ratio`. Vanilla `lab/typst-original/crates/typst-library/src/layout/pad.rs:20-25` reads `rest` from `args.named("rest").or(args.find())`, the first positional relative length.

Provenance: base commit `9191afc6d`; probes compiled with the pinned vanilla `lab/typst-original/target/release/typst` and the baseline crystalline binary `/dev/shm/pkgA/typst-base`, as listed in `/dev/shm/pkgA/sections.tsv` (upstream suite sections that only crystalline rejects).

**Decided behavior.** The first positional length, ratio or relative length is `rest` unless `rest` is named; the body is the remaining positional (content, string, symbol or none). Ratios truncate to zero as in `extract_length` (existing scope-out).

Approved on 2026-12-04 (“Erros só do cristalino”): vanilla-parity correction of value casts.

# L0 — Public HTML frame integration tests
Hash do Código: 0c93ab6e

**Layer:** L3 (integration tests)
**Exclusive consumer:** `03_infra/tests/html_frame.rs`

## Current evidence

- `03_infra/tests/html_frame.rs` — public facade cases.
- `00_nucleo/prompts/infra/pipeline/html.md` — HTML orchestration.
- `00_nucleo/prompts/infra/export/html.md` and `00_nucleo/prompts/infra/export/svg.md` — excluded exporter owners observed by the test.

These are current local source anchors, not a new upstream parity measurement.

## Contract

Exercise the public HTML facade. Disabled HTML feature fails; enabled feature exposes `repr(html.frame) == "frame"` and preserves the existing three signature diagnostics. Text produces one unescaped, block-level inline SVG root with positive intrinsic dimensions, no literal frame tag and no A4 canvas.

A 10pt by 5pt rect using public `red` preserves physical dimensions, viewBox `0 0 10 5` within 0.001pt and color `#ff4136`; CSS `#ff0000` is not a replacement. Nested frames produce one island with the simple island's geometry/paint. `html.elem("frame")` remains a literal tag; the route without frames preserves the existing DOM.

The facade rejects an HTML-only frame body unsupported by the paged island instead of succeeding with empty SVG. Direct export of an unresolved carrier fails closed, without omission, textual fallback or literal frame tag. IDs, attribute order, paths and SVG byte equality are not acceptance. Do not adapt expectations to the candidate implementation.

## Verification boundary

Coverage is limited to public html.frame behavior, not authorship, manifests, hashes or external reports.

## Diagnostic catalog migration (ADR-0133)

Batch `batch5`: the `html.frame` diagnostics are read as `Key(args)` through a local `describe`. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

The test helpers that render a keyed message as `Key(args)` cover the new `MessageArg::QuotedAnd` argument, and the tests that asserted syntax errors as text (`External(duplicate argument: x)`, `no text within stars`) assert their keys (`DuplicateArgument(x)`, `NoTextWithinStars`). Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Diagnostic catalog migration (ADR-0133)

Batch `finalC`: The tests read a message through `Message::debug_description` and assert keys. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Removal of unused production code (L3 package A)

The test compiled through `compile_to_html_string_with_features`, which was removed from `03_infra/src/pipeline/html.rs` (owner `infra/pipeline/html.md`; no production caller). It now calls `compile_to_html_string_with_features_and_serialization` with the same world, source and features plus `HtmlSerializationMode::Crystalline`; assertions are unchanged.

Approved on 2026-12-03 (“Aprovo A”).

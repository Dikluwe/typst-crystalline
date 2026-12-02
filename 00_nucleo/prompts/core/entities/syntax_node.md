# L0 — core/entities/syntax_node
Hash do Código: 86774db8

**Layer:** L1
**Exclusive consumer:** `01_core/src/entities/syntax_node.rs`
**Governance:** ADR-0107, ADR-0129, ADR-0130.

## Contract

Declare private errors and representation modules. Explicitly reexport
SyntaxNode, SyntaxError, SyntaxErrorKind, LinkedNode, LinkedChildren and Side
through entities::syntax_node. NumberingResult/Unnumberable remain pub(crate).
Do not own internal node representations, diagnostic algorithms or navigation.
Own inline facade tests for public paths, UTF-8/trivia, bidirectional iteration,
find/numbering, spanless equality and clone isolation. Children remain private.

## Acceptance

Verify the owned behavior through local tests and its existing integrations.
Preserve public paths and observable results. Ownership, nucleus integrity and
lineage checks must remain valid; no unrelated consumer is authorized by this prompt.

## Diagnostic catalog migration (ADR-0133)

The tests of the syntax tree assert keyed messages instead of text; the error type is specified in `syntax_node/errors.md`. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

# L0 — Shell CLI semantic content projection: structure and layout
Hash do Código: 2b26e20a

**Layer:** L2
**Exclusive consumer:** `02_shell/src/cli/semantic/content/structure.rs`

## Ownership and boundary

This owner holds the field projections of the structural arms: `children` (Sequence and MathSequence), `body` (Par, SmallCaps, Title), `heading`, `shape`, `metadata`, `quote`, `styled` and the residual `body_probe`. The dispatch (`content_to_semantic`'s exhaustive `match`) stays with `00_nucleo/prompts/shell/cli/semantic/content.md`; this unit receives each arm as a free function with the `Fields` accumulator and keeps every clause below with its original wording and evidence. No behavior change.

## Legacy structural projection

- Text: text; Sequence/MathSeq: children; Paragraph/SmallCaps: body; ordinary Styled: child and styles.
- Heading: level and depth equal level, offset 0, numbering null, supplement obtained from the core heading-language owner with None, outlined, bookmarked as bool or auto, hanging-indent auto, and body. Do not duplicate the English supplement table or infer another locale without a style chain.
- Shape: its rect/ellipse/line/polygon func, width/height as auto or serialized lengths, fill and optional stroke.
- Metadata: value; Quote: block/quotes/body/nullable attribution. Other legacy elements expose the current body fallback only when available.

Heading supplement policy belongs to its L1 owner, not an English successor literal in L2.

## Atomization (ADR-0109)

Owner of `02_shell/src/cli/semantic/content/structure.rs`, split from `00_nucleo/prompts/shell/cli/semantic/content.md`. Lists, enum, terms, block, box, place and the other layout elements expose no legacy fields beyond the residual body probe and stay in the dispatch's func-only arm.

Approved on 2026-12-03 (“Faça os itens 1 e 2”): ADR-0109 atomization of the content projection.

## Locatable elements parity (2026-12-04)

See the measurement and evidence in
`00_nucleo/prompts/core/compiler/introspect/locatable.md` (same section).

Decided behavior: `declared` projects the named public fields of a content
through its getters, for the content projection's locatable elements.

Approved on 2026-12-04 (“Sim, corrija”): vanilla-parity correction of locatable elements.

# L0 — Shell CLI semantic value projection
Hash do Código: 587a0fe8

**Layer:** L2
**Exclusive consumer:** `02_shell/src/cli/semantic.rs`

## Ownership and boundary

This owner holds `SemanticValue` and the projection of language values into it: `value_to_semantic`, `paint_to_semantic`, `shape_dimension_to_semantic`, `eval_type_name` and `semantic_field`. The content projection is owned by `00_nucleo/prompts/shell/cli/semantic/content.md`; the JSON/YAML emission by `00_nucleo/prompts/shell/cli/serialize.md`. This prompt was split out of `00_nucleo/prompts/shell/cli.md` by the atomization below; the root owner keeps the command tree, parsing, intent dispatch and the clauses that span units. Clauses moved here keep their wording and their evidence.

## Value projection

Structured projection preserves none as null, booleans, integers, finite floats, strings, effective symbol graphemes, recursive arrays and insertion-ordered dictionaries. Nonfinite floats become null in JSON and .nan/.inf/-.inf in YAML. Bytes become the string `bytes(N)`, not a byte array. Other nominal public values use the core's morphological repr serialization, never Rust Debug, nominal erasure or a shell-owned duplicate repr table. Stroke serialization is covered by this same public repr contract.

## Compact Stroke carrier adaptation

### Evidence and approval

`value-compacto-memoria5-2026-10-08/{before.json.gz,inventory.json}` freezes this
consumer and every Value::Stroke source occurrence; sizes.json measured
272→144 bytes in an external Value model, not RSS. The public carrier is owned
only by `00_nucleo/prompts/core/entities/value.md`. The owner confirmed manifesto
SHA-256 `6badf07a4f58f08e7c60ad2e34dfb9a14a3a6ba55db90045afe046be8e988237`
with `confirmo` on 2026-10-08; the earlier pending gate is therefore satisfied.

### Contract

Semantic serialization/tests construct Stroke Value through existing From and
borrow the payload. Do not print Arc/address or change fields, schema, stdout,
flags, versions, defaults, semantics or phase. Preserve existing tests/oracles;
add relevant RED→GREEN only for new isolation behavior, reseal only the owner,
and revalidate. This consumer does not acquire shared ownership of Value.

## Atomization (ADR-0109)

Owner of `02_shell/src/cli/semantic.rs`, split from `00_nucleo/prompts/shell/cli.md` with no behavior change; `SemanticValue` stays private to the CLI.

Approved on 2026-12-03 (“vamos atomizar o cli”; “Sim, confirmo”): ADR-0109 atomization of the L2 CLI.

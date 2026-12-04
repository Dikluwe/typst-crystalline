# L0 — Shell CLI semantic content projection: inline text
Hash do Código: 7c3f9356

**Layer:** L2
**Exclusive consumer:** `02_shell/src/cli/semantic/content/text.rs`


Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/raw-field-presence.toml sha256:93054c60b918734522155fc8d1140982c656478ffccbc1ce55b14911309e1a5c
- 00_nucleo/prompts/_nuclei/smartquote-semantics.toml sha256:d92a80d952b2cb79d90b96a75a0387cfde2da24f2fd41327de8ab0e647a97f8c

## Ownership and boundary

This owner holds the field projections of the inline text arms: `text` (`Text`'s `text` field), `body` (Strong and Emph), `raw` (`Raw`) and `smart_quote` (`SmartQuote`), with the `smartquote_public_name_tests` regression. The dispatch (`content_to_semantic`'s exhaustive `match`) stays with `00_nucleo/prompts/shell/cli/semantic/content.md`; this unit receives each arm as a free function with the `Fields` accumulator and keeps every clause below with its original wording and evidence. No behavior change.

## Semantic smart quotes

### Evidence and approval

`smartquote-2026-10-06/{before,fields-before,partial-and-html,proposal-controls}.json.gz`
records historical pin `9f2b6e8715237cb086899a42873660fe744622e8`, binary SHA-256,
HEAD/working tree/diffstat/UTC, sources, argv/cwd/environment and stdout/stderr.
PDF observations use extracted text; HTML uses DOM/text and diagnostics.
Markup was converted to Text in eval, losing double/enabled fields; a variable
retained English glyphs under German/French or enabled:false; primes 6'/2"
became quotes. Native-function show and the public name had separate successful
repairs before the semantic gate, but markup was still not SmartQuote.
Vanilla's empty constructor has empty fields; explicit double:false is known,
omitted double is Unset, and enabled:false retains SmartQuote. Filtered show and
set double:false have positive controls. Literal HTML worked through Text while
programmatic SmartQuote was rejected. Literal titles rendered quotes; script
required strings and rejected Content before export in both binaries.

Sources: `markup_stream.rs:79–128` selected glyphs during eval; layout
`smartquote.rs` toggled two flags without preceding text; `stdlib/text/smartquote.rs:112–117`
deleted disabled elements; `observation/elements.rs:242–250` compared existing
fields. Vanilla `typst-eval/markup.rs:141–146` constructs explicit double;
`typst-layout/inline/collect.rs:196–211` resolves style/context;
`typst-library/text/smartquote.rs:119–158` distinguishes primes, apostrophes and nesting.
Human approval on 2026-10-06 ratified public double bool→Option<bool>,
enabled:Option<bool>, the pure helper/context and glyph selection eval→render.
Only conflicting quote clauses are superseded; other ADRs/nuclei/proposals survive.

### Owner responsibility and boundaries

Serialize `Content::SmartQuote` as canonical `smartquote`, including Some field
snapshots, without changing its internal elem_name. The name-only repair did not
certify field presence; the ratified semantic contract does. JSON/YAML emit only
Some properties; preserve omitted None, explicit markup double Some(bool), and
programmatic enabled:false without changing type. Use existing canonical Quotes
Value types; do not include inherited Styles properties or fabricate defaults.
Captured fields remain exact.

The domain preserves SmartQuote identity/fields in eval, then selects glyphs in
each target's rendering composition. Paged uses its owner; HTML remains semantic
and cannot call paginated layout for quotes (ADR-0128). Context selection uses
one pure L1 helper with per-flow/compilation state, no I/O, globals, vtable,
property registry or copied upstream memoization algorithm. Stack/state is a Tekt
mechanical choice; acceptance observes language, known/omitted fields, glyphs
and style. HTML escaping remains with its owners. No new modes/flags, unsafe,
watch API or math-phase change is authorized. General Styled morphology remains
independent debt measured by eval-markup-disabled; this contract certifies no
global equality for that case. Use exclusive ownership, pinned invariants and
RED→GREEN.

## Lexical Raw fields

### Evidence and approval

`content-serialization-2026-10-14/{before,raw-controls}/results.json.gz` records
HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, uncommitted tree/UTC, sources/owners,
status/diffstat/argv/binary hashes and historical pin
`9f2b6e8715237cb086899a42873660fe744622e8`. CLI emitted func empty without
children for []; raw-default/lang emitted only func raw. JSON.encode separately
lost Source fields. `cli.rs:1152–1192` already unwrapped Source; Empty/Raw branches
were missing. The pin exposes empty sequence and explicitly known text/lang.
`raw.rs:21–25` and `markup.rs:78–136` lost omission and collapsed absent/false/none;
the pin distinguishes them through fields, equality and encoders. These are
language semantics/morphology, not Rust mechanics.

Manifesto `b799576490d06bb6fde27c32c78572b63e1279b599d4684629fe4484bc4e0a45`
was approved; receipt:
`lab/history/construction/records/00_nucleo/materialization/raw-presenca-2026-10-14/approval-receipt.json`.
This approval completes Raw lexical presence and supersedes only earlier
absence-of-mask/incomplete-presence restrictions. It grants no other render/
default/phase change.

### Contract and acceptance

Raw CLI uses the getter for known `text,block,lang` in that order across
JSON/YAML/eval/query. Never derive lexical presence or default fields from a bool,
None or render state. Keep Some snapshots exact, including empty.

The initial presentation correction changes no public struct/signature/flag/mode/
phase. Require RED before code and RED→GREEN, suite/build/lineage plus JSON/YAML,
query/snapshot/default regressions. Preserve outputs without claiming YAML byte
identity for valid alternate representations of the same value.

## Atomization (ADR-0109)

Owner of `02_shell/src/cli/semantic/content/text.rs`, split from `00_nucleo/prompts/shell/cli/semantic/content.md`. `Text` projects `text`; Strong and Emph project only `body`; the public `smartquote` name stays with the canonical-name decision in the dispatch owner.

Approved on 2026-12-03 (“Faça os itens 1 e 2”): ADR-0109 atomization of the content projection.

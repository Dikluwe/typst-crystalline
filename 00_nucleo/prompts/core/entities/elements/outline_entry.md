# Prompt L0 — `entities/elements/outline_entry` — `OutlineEntryElem`
Hash do Código: bf0af16d

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/content/source-origin.toml sha256:059eb35863a413593c98fb7195a521e3d019dadf461433e9c42422218be89065

**Layer:** L1
**Exclusive consumer:** `01_core/src/entities/elements/outline_entry.rs`

## Evidence before public entry

Historical upstream 586e1bd43 outline.rs:468-522,668-674 constructs
entry(level:1,element:heading(body:[H])); synthesized entries expose full
heading,level and default fill repeat(body:[.],gap:0.15em). body() returns
[H]; strong yields cannot outline strong.

## Contract and private causal data

OutlineEntryElem is static native identity outline.entry, never Dynamic.
It stores level:usize>0,element:Content,fill:Option<Content>; get_field exposes
these three. plain_text follows the outlinable body's text. Both maps recurse
into element/fill. body() supports Heading in this bounded slice, returning
semantic Content rather than flattening to text; other variants fail explicitly
in the call consumer. No scopes/eval logic lives here. Locatable kind is
OutlineEntry and participates in query.

The separately gated prefix/page contract adds private realized semantic
prefix and causal Location, not reflected fields. Direct entries initialize
both absent; introspector-synthesized entries receive them. prefix() returns
preserved Content or none; stdlib page() uses Location. Walkers preserve
metadata, transforming prefix Content only. The structural-outline owner explicitly records human approval on2026-09-14
for this prefix/page contract (archived original at
`lab/history/prompt-consolidation-2026-10-18/records/00_nucleo/prompts/core/compiler/stdlib/structural/outline.md`, original lines 210–214).
This satisfies the bounded gate; it is documentary approval evidence, not an
inference from implementation. inner/indented remain separately owned and
outside this entity's original slices.

## Measured query/body repair and transparent carriers

`lab/results/construction/diagnostics/tekt-v16-introspect-walk-2026-10-16/before.json.gz`
records HEAD 06848cdcb5450f2c555626bf116bc7acd82bd82b,uncommitted tree/UTC/exact
diffstat/source hashes/binaries. measurement-before.json/measurement-fields-before.json
at pin9f2b6e8715237cb086899a42873660fe744622e8 measured direct/synthesized/mixed
entry query counts1/1/2 upstream versus 0/1/1 local; direct body() failed
cannot outline heading. Source sites: outline_entry.rs:61 accepted only bare
Heading,99 gave NativeElement; extract_payload.rs:148 discarded OutlineEntry;
walk.rs:805 treated terminal; outline_entries.rs:38-61 synthesized after walk.
Generic map_content visits element/fill; realized.rs:139-281 uses it to certify
origins, requiring Located-heading controls without treating a referenced
heading as rendered descendants. Upstream outline.rs:472-481 is Locatable.
Refuters include wrong query/fields/body,phantom headings,duplicates or changed
synthesis/order/labels; this is language behavior, not PDF/Rust equality.

body() traverses only Source/Located by reference to the semantic variant,
returning cloned Heading.body or the same cannot outline <elem> error.
Keep stored element intact; never unwrap Realized/Strong/Emph/Styled,execute
callbacks,invent Location/prefix,expand outlinable types or walk referenced
fields as visual content. Preserve signatures/constructors/fields/payload/maps/
get_field. This supersedes earlier limited OutlineEntry caveats only within
the measured repair and pinned source-origin invariant.

## Acceptance

L0 precedes colocated real functional RED; retain existing controls and old CLI
measurement. Repeat direct/synthesized/mixed body()/field fixtures at language
level, not PDF bytes. Separately record RED for Located(Source(Heading)) and
Source(Located(Heading)), retaining Strong semantic body and unchanged element.
Real-workspace disposable Content sentinel must add E0004 at six W1–W6 sites
only after repair, without other errors; preserve logs/inputs. Reseal only five
pairs after valid V15/V26. Build/workspace suite/fmt/Clippy all-targets warnings+
unfulfilled expectations errors/strict Rustdoc/strict-reverse lineage/diffcheck/
differential SARIF required. Historical expectation: six V16 removed 239→233,
six informative V19 added; extractor complement loses one alternative and
needs_fresh_index moves OutlineEntry false→true. No new V20/other diagnostics
after span mapping. V19 uniform consequences are not per-alternative execution
coverage. No suppressions/global config;12GiB/no swap/one Cargo job,heavy jobs
sequential with state/UTC/hashes. Internal ADR-0127 repair adds no API/default/
phase/compatibility; other V16/global work remains open. The original repair
package excluded publication/commit/push.

## Borrowed prefix access

tekt-v16-bibliography-static-2026-10-17/before.json.gz under diagnostics records
the same HEAD/tree/source/hashes/status/diffstat/UTC; outline_entry.rs:73-75
returned cloned Option<Content>, preventing borrowed traversal across modules.
This measures navigation contract/cost, not language or heap improvement.
Add only crate-private prefix_ref(&self)->Option<&Content> using prefix.as_ref().
Preserve public prefix(),fields/construction/Location/body/maps/all behavior.
The static visitor borrows without navigation clones. Local tests check direct
entry None and a reference to stored realized prefix; pointer identity is not
parity evidence. Internal ADR-0127, no public/trait/default/phase change;
validate with the three-owner I2 package/restricted reseal,12GiB/no swap/jobs 1,
no publication.

## Historical record

`lab/history/prompt-consolidation-2026-10-18/records/00_nucleo/prompts/core/entities/elements/outline_entry.md` preserves the original evidence and chronology.

## Diagnostic catalog migration (ADR-0133)

Batch `finalE` (2026-12-02), External audit: `OutlineEntryElem::body` returns a keyed `Message` (`CannotOutline`) instead of a `String`. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Internal link destination parity (2026-12-07)

Measurement and the full owner list are recorded in `00_nucleo/prompts/core/compiler/stdlib/structural/markup.md` (same section). Vanilla's `outline.entry` field `element` is the outlined element itself, so `it.element.location()` is the heading's location (`lab/typst-original/crates/typst-library/src/model/outline.rs:465–475`). At base `get_field("element")` returned the bare content (`01_core/src/entities/elements/outline_entry.rs:149` at base), so in `model/outline.typ` `outline-entry-complex` `it.element.location().position()` was `(page: 1, x: 0pt, y: 0pt)` and the location was not among `query(heading)`'s locations (measured probe). What must hold: for a realized entry, `element` is `Value::LocatedContent` of the element at its `element_location`; an entry built directly keeps the bare content. RED-first test: `realized_entry_element_field_carries_the_heading_location` (measured RED at base).

Provenance: base commit `1932bf904033b238808912cdd03d05317cb19aef` (clean tree), base release binary SHA-256 `ae579e09fc067a0774443e96bcfe07e51bef6f46c37bc7ca34165cf57cd7104e`; after: uncommitted working tree of this package; pinned vanilla `a6dcd82927b2a44bb089bc9151e29566e84e7d5a`.

Approved on 2026-12-07 (“Sim, continuar”): vanilla-parity correction of internal link destinations without a pipeline phase change.

## Figure entries (2026-12-12)

Measurement (HEAD `e330e9760770554aa7959ac10ee82b26eafb4a02`, clean tree, debug binary SHA-256 `a257bc3ab2ac4e396ba8ae759a8c551b1b2f346f4bf04ce90ef6cc35f0db5dee`; pinned vanilla `a6dcd82927b2a44bb089bc9151e29566e84e7d5a`, SHA-256 `e36333ee02be2066646ad632996d92468af9a60b834c6e518ce00ccf3221bb3b`; cases and output in `lab/results/construction/diagnostics/figure-outline-parity-2026-12-12/`, 2026-12-12T20:59Z); cause and contract in `00_nucleo/prompts/core/compiler/eval/rules/outline.md` (section “Figure outlines realized like heading outlines”). Vanilla `figure.rs:492-498`: a figure's outline body is its caption body, or empty without caption.

What must hold: `body()` also accepts a Figure (through the same Source/Located traversal), returning its caption body or empty content when it has no caption; other non-heading elements keep the `cannot outline` error.

Approved on 2026-12-12 (“Approve phase change”): figure outlines move from layout to the post-introspection eval realization (ADR-0127 pipeline phase change), as a vanilla-parity correction.

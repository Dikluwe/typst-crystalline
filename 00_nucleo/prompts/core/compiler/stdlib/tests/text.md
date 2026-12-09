# L0 — compiler/stdlib/tests/text
Hash do Código: 78404ab8

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/paragraph-costs.toml sha256:d6c54bdd10c4ee5884a9a46bbdabaad3ffdea3aa0e4ad905411f6b43d1b6286b
- 00_nucleo/prompts/_nuclei/smartquote-semantics.toml sha256:d92a80d952b2cb79d90b96a75a0387cfde2da24f2fd41327de8ab0e647a97f8c

**Layer:** L1 test-only
**Exclusive consumer:** `01_core/src/compiler/stdlib/tests/text.rs`
**Governance:** ADR-0107, ADR-0129, ADR-0130.

## Evidence before specification

Historical probes against `9f2b6e8715237cb086899a42873660fe744622e8` retain their original snapshot limits and do not certify later pins. The October reference was `bd5ebec285505889e8ff1d4f68804ab147a699f3`. Read `lab/parity/vanilla.json` for new comparisons. Language semantics, syntax, morphology and observable diagnostics govern acceptance; enum/match/algorithm structure is mechanics. Source inspection is not inferred upstream intent.

correcao-politica-hifenizacao-2026-09-28/before-pdf/resultados.json preserves 52 bilateral inputs/state initial.json/sources/commands/boxes; absent/Auto/false/true collapsed in Tekt and invalid hyphenate/justify/linebreaks were ignored. Source eval/rules 2972-3010,3407-3420/structural par 119-126/break_selection 39 versus pinned text 545-565/par 227-242,627-636 supports typed policy.

correcao-hardcode-paragrafo-2026-09-28/before-pdf 20, initial/before and pinned text 391-393/inline line 518-525 distinguish bool overhang from ignored values. Initial suspicion of selector cost was refuted before code by pinned linebreak 551-559/line 138-139 disabling justification on mandatory final line. Constants 0.55 width,135base,5distance,0.15increment are measured algorithm meanings, not configurable merely by renaming. Text identity originally remained literal pending separate approved carrier.

correcao-custos-paragrafo-2026-09-28/before-pdf 66, initial/before and pinned text 1507-1564/inline mod 240/linebreak 29-30,961-962 measure Dict/Ratio/partial folding/shared-scope/default 135/100ratio. First after-first-resultados/proveniencia 66 refutes absolute Styled-channel rejection: inline/restore choices differ because preparer refuses glyph-neutral costs while complete Styled factoring already occurs before Par. Widow/orphan before-pdf 78/before-extra 24/state/source in correcao-viuvas-orfas-2026-09-28 distinguish 2+2 versus 3+1 and strict positive enablement/pairs/full 3 grouping, no intent inferred. core-quotes-green.log later refutes old Bool fixture for ratified optional double/enabled semantics.

## Exclusive test contract


Own only the text regression tests and their local fixtures/assertions. Use the private shared support fixtures. Preserve arguments, diagnostic messages, spans and language-level observations. Expectations must be independent of candidate output. Do not implement namespace behavior or transfer production contracts into this test consumer.



Test constructor hyphenate Bool/Auto/custom transport and invalid-type measured error, preserving unrelated arguments. Overhang false/true Styled transport/body integrity and Auto/Int/Str rejection use language values/types, no debug representation. Preserve final-line natural justification/default formulas and independent textual-identity controls; later identity carrier has separate ratified owner.

Costs tests cover all four Ratio fields/empty/invalid types/body intact; cast/fold/restoration/error-priority tests belong independently to `00_nucleo/prompts/core/compiler/text_costs.md`. Existing defaults retained; partial fragments do not choose paragraph shared cost, whole wrapper factoring remains existing realization before Par. Permit exactly text.costs.hyphenation/runt/widow/orphan as glyph-neutral Styled preparation whitelist, restore temporary push before planner shared read. No word space/boundary from cost difference or new phase/flag/API. Hyphenation/runt use configured weights; widow/orphan effect only certified regional subset, not arbitrary geometry.

Regional owner `00_nucleo/prompts/core/compiler/layout/paragraph_pagination.md` owns whole pre-emission vertical certification/group/admission over already-chosen ranges, no reselection/glyph/new_page duplication. Original measured subset has uniform size/edges/leading equal to exterior, baseline_offset 0/finite nonnegative edges, constant root page geometry, no columns/cells/subframes/notes/floats/active regional transaction; Auto bounds need no protection. Later measured same-size/leading mixed-face expansion remains its own explicit owner certificate, not inferred from this earlier test corpus. Respect initial baseline/Block chain/new-page resolved margins; advance only with current material and group fitting next region. Too-tall groups ordinary-progress once/content preserved, no new_page loop. text_costs widow/orphan independent defaultRatio 1/strict>0; exercise default protection with linebreaks omitted and justification disabled. Check the existing justified automatic strategy and refused contexts separately. Emit unchanged carriers/justification/open tail/lexical restoration.

Add meaningful RED→GREEN for same words 2+2 not 3+1, whole three, orphan off independently, excessive group/restoration/default without flag; real boxes/words/pages, no XML-group line counting. Preserve original types/spans/fallback controls. Ratified quotes adapt expected fields None versus Some and disabled remains SmartQuote, with all argument/validation coverage and no extra productive change.

## Acceptance and limits

Only measured property/whitelist/regional scope supersedes earlier atomization discard restrictions. No new public fields/signatures/trait/default mode/phase, no universal variable-width/RTL/regional/performance claim. Preserve existing local/integration/public-path observables/1:1 pins, L0 before functional tests/code, full suites/build/lint/strict lineage/restricted reseal. Do not infer implementation/test completion from this specification or hide fallback limits.

## Diagnostic catalog migration (ADR-0133)

Batch `batch4`: the tests of this owner read the diagnostics of `panic`, `assert` and the other migrated stdlib functions through `described`, and assert their key and arguments instead of their text. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

Batch `batch8` (ADR-0133): the tests of this owner assert the keys and arguments of the layout, realize, introspection and entity diagnostics instead of their former text. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Argument and value parity (2026-12-05)

**Measurement.** `p284_native_decoration_scope_out_evade_e_background_erro_explicito` (`01_core/src/compiler/stdlib/tests/text.rs:78-97` at the base) asserted that `evade` was unsupported; vanilla declares `evade: bool` (`lab/typst-original/crates/typst-library/src/text/deco.rs:57`; `text/deco.typ:underline-overline-strike`).

**Decided behavior.** The test becomes `p284_native_decoration_aceita_evade_e_background_erro_explicito`: `evade` is accepted and `background` keeps its explicit unsupported error.

Provenance: base commit `28206150d` (clean tree). Each upstream section was compiled with the pinned vanilla `lab/typst-original/target/release/typst` and with the crystalline release binary built from that commit, then from the uncommitted working tree of this package (`/dev/shm/build-pkgC/release/typst`, files listed by `git diff HEAD --stat`); the scratch sections ran from a temporary directory under `lab/typst-original/tests`, removed afterwards.

Approved on 2026-12-05 (“Continue com os erros só do cristalino”): vanilla-parity correction of element arguments and values.

## Spacing, smallcaps and bibliography parity (2026-12-08)

Tests cover the optional boolean `smallcaps.all` field and the `text.spacing` cast (ratio, length, rejection of a string as `ExpectedFound(relative length, string)`).

Approved on 2026-12-08 (“Sim, continuar”): vanilla-parity correction without a pipeline phase change.

# L0 — Mathematical style glyph mapping
Hash do Código: 13de3c50

**Layer:** L1, pure domain. **Exclusive consumer:** `01_core/src/entities/math_style.rs`.

## Evidence and responsibility

`lab/results/construction/diagnostics/diagnostico-math-style-passo-311a.md` chose existing Content::MathStyled plus on-demand Unicode codepoints/compact exception table for twelve public math-style functions bb/bold/cal/frak/italic/mono/sans/scr/script/serif/sscript/upright. Historical upstream uses codex::styling::to_style/MathStyle::select;that external crate was not authorized then (superseded: see “Styled characters come from codex”). This module owns MathStyleKind and pure mapping,not constructor/style application/layout. The old≈120LOC estimate and historical ADR references are chronology,not implementation-size/dependency authority.

Historical byte/codepoint measurements in the original mapping,Greek,Roundhand and symbol rounds,with unit guards math_style.rs:248–420,support mappings below. They do not certify font-byte identity. Latin default xversus𝑥/Greekαβversus𝛼𝛽 established separate causes in the cited diagnostics;later symbol probes used actual pdftotext/ToUnicode from both PDFs,not glyph appearance.

Roundhand=implicitly-bold Script was explicitly refuted:codex to_roundhand is script+VS2,not forced bold. Measured `$scr(A) cal(A) scr(L) cal(B) scr(B)$` emits `1D49C FE01 1D49C FE00 2112 FE01 212C FE00 212C FE01` in both. The later Roundhand/Greek-symbol rules below supersede only conflicting historical notes/table wildcard shorthand;all other limits remain.

## Public data and pure interfaces

```rust
#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
pub enum MathStyleKind {
    Plain,
    SansSerif,
    Chancery,
    Roundhand,
    Fraktur,
    Monospace,
    DoubleStruck,
    Script,
    SScript,
    Display,
    Inline,
}
pub fn styled_chars(
    c: char,
    kind: MathStyleKind,
    bold: bool,
    italic: Option<bool>,
) -> impl Iterator<Item = char>;
```

Seven glyph families select codepoints; bold and italic are orthogonal Content::MathStyled flags, not enum variants. Plain is default serif, Chancery is cal, Roundhand scr, DoubleStruck bb. The four size families Script/SScript/Display/Inline carry no variant: their characters are styled as Plain. Their size factors remain 0.7/0.5/1.0/1.0.

## Styled characters come from codex (2026-12-23)

Measurement (base commit `3359046e0ab29f5aed7f167cc81de4c4791bb5ae`, clean tree; release binary built from it; pinned vanilla SHA-256 prefix `e36333ee02be2066`; 2026-12-23): in the upstream sections `math-style-exceptions`, `math-style-greek-exceptions`, `math-style-hebrew-exceptions` and `math-style-fallback` the base keeps upright or regular characters where vanilla draws double-struck Greek and sum, italic double-struck D d e i j, bold sans-serif Greek, bold digamma and the letterlike Hebrew symbols. The base table also gave ϖ U+1D718 and ϰ U+1D71B, the reverse of their Unicode names (U+1D718 is the italic kappa symbol, U+1D71B the italic pi symbol).

Source: vanilla styles every character with `codex::styling::to_style` and `MathStyle::select` (`lab/typst-original/crates/typst-library/src/math/ir/resolve.rs:299,349`), from the codex revision `2e43ab9` that the workspace already pins.

Classification: language (which characters math text produces), vanilla-parity correction; no protected contract, default or pipeline phase changes (ADR-0107, ADR-0127 continuous flow). It supersedes the earlier statements of this owner that the codex styling module was not authorized and that Greek outside Plain passes through, together with its mapping tables.

What must hold:

- `styled_chars` is selection followed by conversion in `codex::styling`; this unit keeps no codepoint table of its own;
- the variant comes from the kind, `bold` is the flag, and an omitted `italic` follows the automatic rules of each script;
- the result is one character, followed by its variation selector for chancery and roundhand Latin letters;
- it stays pure: no I/O, state or cache.

The L1 allow-list of `codex` in `crystalline.toml` gains `MathStyle`, `MathVariant` and `to_style`, two plain enums and one pure function.

After (uncommitted working tree on `3359046e0a`; full upstream suite, 2026-12-23): `math-style-exceptions` and `math-style-greek-exceptions` now match vanilla, `math-frac-implicit-func` goes from 90 to 10 px, `math-style-fallback` and `math-style-hebrew-exceptions` draw the same characters with smaller residual differences, and no section changes class for the worse.

Approved on 2026-12-23 (“Sim, pacote das letras”): vanilla-parity correction of math character styling, without a pipeline phase change; reviewed and approved by the user on 2026-12-23 (“Sim, aprovo”), including the three `codex` names in the L1 allow-list.

## Exhaustive enum decisions and verification

This section records an earlier round. The functions `map_glyph_vs`, `letter_base`, `digit_base`, `bmp_exception` and `greek_plain` that it names no longer exist (see “Styled characters come from codex”); its requirement that matches over `MathStyleKind` name every variant still applies.

math_style.rs:128,203,214,248 and tekt-enums-2026-10-16/before.json.gz preserve HEAD06848cdcb5450f2c555626bf116bc7acd82bd82b/tree/UTC/source/L0/config/status/exact diffstat/hash-checked prior owner. Previous SARIF eleven warnings/one V16 note across seven owners,including latent fallbacks,measures Rust enum evolution rather than language defect/upstream intent/AI gain.

Only nominal patterns change:map_glyph_vs None names Plain/SansSerif/Fraktur/Monospace/DoubleStruck/Script/SScript/Display/Inline. letter_base final None names Roundhand/Display/Inline,retaining explicit Script/SScript and other flags/arms;private Roundhand helper stays None because map_glyph normalizes first. digit_base None covers(Plain,false)and(Chancery/Roundhand/Fraktur/Script/SScript/Display/Inline,_). bmp_exception final None names all eleven first-axis enum variants,retaining open flags/char `_` and exception precedence;char is not artificially enumerated. greek_plain's two char/bool fallbacks remain. Add corrected three Unicode examples and Display/Inline/Script/SScript unchanged glyph/VS controls,no pin/new-parity/variant/default/grammar change.

Keep bodies/order/guards/public enum-fields-traits-signatures/defaults/dependencies/compatibility/phases,no moved owner logic/helper hiding catch-all/suppression. New enum variants must require compiler review. Precode local behavior/V16 scoped RED;disposable workspace sentinel variants independently in Color,ColorSpace,MathStyleKind,FuncRepr,StateUpdate with offline locked typst-core check/one job/shared artifact cache/full source-hash-argv-UTC-diagnostics. Each21selected matches shows no E0004 there before,required E0004 after regardless of other copied-workspace errors. Real no-sentinel build/tests approve code;negative probe is no parity proof,no productive edits during commands.

Scoped direct/reverse lineage only,no global repair. Full build/workspace suite/strict all-target Clippy warnings+expectations/fmt/Rustdoc−Dwarnings/fourHTMLindexes/V1-V5-V15-V26/reverse/SARIF no new warning/diffcheck,12GiB/swap0/jobs1/sequential,frozen provenance,unchanged tolerance/fixture. External V16 including latent T027/T158/T160 stays outside this batch.

On an explicitly authorized upstream resync,inspect pinned math/style.rs and codex styling changes;update necessary enum/base/exception L0 before code and lineage,record any new parity class under applicable ADRs. Unicode additions to U+1D400–U+1D7FF require base review if they occur. This is synchronization policy,not permission to move the repository's pinned oracle unilaterally.

Archive: `lab/history/prompt-consolidation-2026-10-18/records/00_nucleo/prompts/core/entities/math_style.md`.

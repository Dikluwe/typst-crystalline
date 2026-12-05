# L0 — entities/color/conversion
Hash do Código: 33417efc

**Layer:** L1
**Exclusive consumer:** `01_core/src/entities/color/conversion.rs`

## Extraction and numerical evidence

Clean HEAD `ea7ae25ab` on 2026-09-30 places the extracted block at color.rs:280–714. This establishes ownership, not performance/parity improvement. Own process-space conversions and sRGB byte/float representation while preserving public signatures, rounding, formulas, spot identity, defaults, pipeline phase, compatibility and L1 purity/static dispatch.

`lab/results/construction/diagnostics/qualidade-ci-2026-10-13/color-literals-before.json.gz` preserves the Rust 1.92 Clippy inventory, originals/proposals, independent probe and tree provenance. All 50 excessive-precision literal replacements compile to identical f32 bits. Use those representable spellings without changing formula/order/signature/output; do not shorten f64 contexts. That original slice excluded transcendental changes, which the subsequent separately measured decision below permits.

`lab/results/construction/diagnostics/cores-ci-2026-10-13/{before,constructors-before,evidence}.json.gz` records HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, uncommitted tree/hashes/UTC/status/diffstat and historical vanilla pin `9f2b6e8715237cb086899a42873660fe744622e8`, oracle SHA-256 `7fa91e57df43593beef70967898d776d69c8f593b1f324ccb552290821c171ea`. clippy.toml disallows native f32 sin/cos/atan2, still used at conversion.rs:60–61,246 and interpolation.rs:200. Upstream configures palette without defaults and with libm; palette0.7.6 num/libm.rs:5–41 calls sinf/cosf/atan2f; both locks pin libm0.2.11. Color/gradient/alpha/hue probes retain preexisting constructor rejection and gradient.sample(25%) chroma discrepancy without normalization.

`lab/results/construction/diagnostics/limites-cor-2026-10-13/{before,parents-before,evidence}.json.gz` preserves the same HEAD/tree/pin/binary provenance. red.rotate(45deg) exposes negative local blue versus upstream zero; rgb(10%,20%,30%,40%) exposes 10.2%/30.2%; LinearRgb accepts256/alpha−1% rejected upstream; negative Oklch chroma becomes chromatic locally versus gray. Preserve complete public digits in the evidence. Upstream color.rs:1825–1895 distinguishes clamped FromColor, identity and from_linear; palette convert/from_into_color.rs:53–59 clamps after conversion. encoding/srgb.rs:100–120 uses reciprocal multiplication for linear decode and mul_sub for encode; num.rs:718–722 does not fuse mul_sub. oklab.rs:355–368 clamps chroma before polar conversion; hues.rs:155–157 uses libm sincosf. The old fused-encode clause was wrong for this source.

The first rotate repair still failed without changing tolerance. hue-intermediate.json within evidence measures equal L/chroma but hue 28.442533493041992 upstream versus 28.442523956298828 locally, propagating into RGB after+45°. palette hues.rs:134–146 uses PI+atan2(-b,-a) then degrees; local atan2(b,a)/rem_euclid had observably different f32 rounding. No red-specific constant or relaxed tolerance is justified.

## Measurement before the forward CMYK decision — 2026-10-21

The current facade evidence in `00_nucleo/prompts/core/entities/color.md` is shared context, not a second consumer authorization. Its underlying `lab/results/cmyk-box-corrections-2026-10-21/cmyk-before-v2/{receipt.json,source-state.json.gz}` freezes uncommitted HEAD `cf21f47a3b63f0e9fc5308925e1d0b67925e7227`, exact dirty stat and inputs, UTC `2026-10-21T23:25:57.418317+00:00`–`2026-10-21T23:25:58.345718+00:00`, product `01802238278d24a6291fb5f6a235f92b5544a723330891169ea638bb724b3cc7`, and oracle `bd5ebec285505889e8ff1d4f68804ab147a699f3`/tree `cac836c07e4dec2a89219370428292393a3216b5`/binary `9b2373155e9c05bbb0daf5755bf4be88a11e64bd6b4f8b376648fa27303373b9`. Exact language comparisons are RED in 68/71 primary rows, 3/9 controls, 587/625 byte-lattice rows and 256/256 deterministic interior rows, with no input drift.

Pinned `visualize/color.rs:2239–2263` rounds `(component * 255.0)` in f32 with half-away-from-zero before byte projection, evaluates its perceptual fixed profile, then returns `f32::from(byte) / 255.0` and alpha one. The source/purity audit and profile identity are in `lab/results/cmyk-box-corrections-2026-10-21/agents/cmyk/source-audit.{md,json}`. The 881-row lab prototype ledger supports feasibility only; production must still pass the same public language corpus and downstream controls with its actual pinned dependencies and source state.

## Conversion contract

Use pinned libm sinf/cosf/atan2f at corresponding sites, with explicit symbol whitelist; retain formula/order/alpha/hue paths/spot identity. Encode sRGB as powf*1.055−0.055 without fusion. Keep fused exponential decode and linear `(1/12.92 as f32)*c`. Private polar conversion clamps chroma minimum to zero and uses pinned sincosf, shared by Oklch→sRGB and Oklch→LinearRgb; whitelist sincosf. Color→Oklch helpers use measured PI+libm::atan2f(-b,-a), degrees and existing circular normalization.

For to_space(Srgb), clamp converted channels/alpha to 0..1 only on upstream FromColor paths; preserve Srgb identity and raw LinearRgb→Srgb from_linear without added clamp. to_rgba_f32 remains raw for existing consumers, never a global clamp. For to_space(LinearRgb), convert Oklab/Oklch directly by matrix without intermediate encode/decode, clamping converted FromColor results; other sources use existing decode and identity stays identity. That earlier numerical repair excluded CMYK/ICC; the separate measured forward CMYK correction below supersedes that exclusion only for its exact scope. Keep every other-space formula unchanged.

## Canonical pure CMYK projection

This owner alone wires a private child module `icc` to the existing `Color::Cmyk` arm in `to_rgba_f32`. The helper's exclusive implementation specification is `00_nucleo/prompts/core/entities/color/conversion/icc.md`; no public module/re-export is added. Delegate source f32 channels to the pure fixed-profile helper, return exact normalized RGB and alpha one, and remove the naive arm formula. `to_srgb`, `to_space(Srgb)` and `to_hex` must use this same canonical result, with no second color calibration. Existing downstream `to_space` routes consume the corrected CMYK projection while retaining their own numerical and alpha contracts. Spot explicit fallback already uses `to_process`; ensure its CMYK result reaches the same projection without changing Spot value/space/equality before explicit conversion.

CMYK constructor fields, same-space `to_space(Cmyk)` identity, `.components()` with/without alpha, direct lighten/darken, and inverse RGB→CMYK remain unchanged. Quantization happens only at forward profile projection, never in CMYK storage or general numeric RGB inputs. Non-CMYK raw range/alpha, transfer functions, direct Oklab/Oklch routes, the known-upstream-bug Luma alpha preservation, errors and exhaustive enum domains remain protected.

Authorize only the helper owner's pure moxcms 0.8.1 capability set and immutable `typst_assets::icc::CMYK_TO_XYZ`, with default moxcms features disabled and pxfm 0.1.24 pinned. This explicitly supersedes the earlier no-dependency/ICC-change constraint for this private correction; it does not permit profile instances, metadata/default/parser paths, clocks, I/O, mutable globals, lab imports, unsafe, or blanket lint exclusions. Observe V14 with exact declared types/symbols rather than suppressing it.

## Explicit enum domains

The numerical-repair SARIF in limites-cor evidence identified V16 at conversion.rs:383. Oklab/Oklch have direct routes; enumerate Srgb/Luma/LinearRgb/Hsl/Hsv/Cmyk/Spot for the remaining LinearRgb decode arm, keeping its body. Future variants require a compile-time decision.

The later `lab/results/construction/diagnostics/tekt-enums-2026-10-16/before.json.gz` freezes sources/owner/config/hashes/UTC/status/diffstat at the same uncommitted HEAD, with eleven warnings and one note across seven owners plus nonemitting fallbacks. At conversion.rs:230, to_oklab_p476 names Srgb/LinearRgb/Oklch/Hsl/Hsv/Cmyk/Spot fallback, retaining direct Oklab/Luma. to_oklch_p476 names every variant except Oklch in fallback. Target-Spot ProcessToSpot and to_process process-clone branches name the eight process spaces, retaining both Spot arms/order and Spot projection. Do not change any formula, operation order, rounding, error or identity. Rust exhaustiveness is mechanics, not inferred upstream intent or AI benefit.

## Acceptance

L0 precedes observable RED tests and implementation under continuous ADR-0127 without public API/binding/default/compatibility/phase changes. Replace empty smoke coverage with independent oracle-referenced conversions, quadrants and alpha. Verify rotate channels/Oklch reconversion, target bounds, raw LinearRgb→Srgb control, alpha, negative chroma, independent public component values and nominal-red hue at unchanged tolerances. Retain color/gradient regressions, L1 suite/build/lint and ownership hashes. Remaining probe differences stay visible, without generic parity or performance claims.

For the new CMYK correction, add oracle-based RED regressions before implementation through existing public Color conversion methods and existing native constructor fixtures. Include endpoints, independent interior points, original calibrated vector and half-byte boundaries; check exact normalized f32 channels/alpha as well as hex. Retain raw numeric RGBA precision, same-space CMYK fields, Spot projection and identity controls. Re-run the immutable 71+9+625+256-row language corpus with empty stderr, exact decoded numeric/hex equality and no new tolerance. Only independently refuted naive endpoint/black-roundtrip expectations may change, after root records RED, preserving all affected target/alpha assertions. Profile unit tests supplement rather than replace these public checks. Retain all existing color/operator/gradient, Hash, full lint and direct/reverse lineage gates; finite forward evidence does not certify inverse conversion, arbitrary ICC, exports or all color parity.

For the recorded V16 repair, obtain functional local tests and scoped lint RED first. In a disposable workspace only, add sentinel variants to Color, ColorSpace, MathStyleKind, FuncRepr and StateUpdate. Run `cargo check --offline --locked -p typst-core` with one job and shared artifact cache; record sources/hashes/argv/UTC/diagnostics. Each of 21 selected matches must change from absence of its own E0004 to E0004 at that match, regardless of other failures. Unsentinelled compile and real behavior tests approve production; the negative probe does not prove parity. Never edit productive definitions during probe commands.

This is ADR-0127 continuous internal maintenance: no enum/field/trait/signature/default/dependency/compatibility/phase change or ownership move. Restrict direct/reverse resealing. Revalidate build, workspace/all-target Clippy with `-D warnings -D unfulfilled_lint_expectations`, fmt, full workspace tests, Rustdoc `-D warnings` and four HTML indices, strict V1/V5/V15/V26 and reverse lineage, no-new-warning SARIF and diff checks. Heavy jobs are sequential under MemoryMax 12 GiB, swap 0 and one job. Do not relax historical fixtures/tolerances. External V16 debts, including nonemitting T027/T158/T160, remain open.

## Historical record

`lab/history/prompt-consolidation-2026-10-18/records/00_nucleo/prompts/core/entities/color/conversion.md` preserves the original evidence and chronology.

## Argument and value parity (2026-12-05)

**Measurement.** Vanilla converts luma to CMYK with fixed weights, `l = 1 - luma`, `cmyk(0.75l, 0.68l, 0.67l, 0.90l)` (`lab/typst-original/crates/typst-library/src/visualize/color.rs:2572-2575`); `cmyk(luma(40))` is `cmyk(63.24%, 57.33%, 56.49%, 75.88%)` (`visualize/color.typ:color-conversion`). Crystalline `to_space` (`01_core/src/entities/color/conversion.rs:426-438` at the base) used the naive RGB formula for every source and produced `cmyk(0%, 0%, 0%, 84.31%)`.

**Decided behavior.** A luma color converts to CMYK with the language weights; other sources keep the naive RGB formula, as vanilla does. RED-first test: `luma_converts_to_cmyk_with_the_language_weights`.

Provenance: base commit `28206150d` (clean tree). Each upstream section was compiled with the pinned vanilla `lab/typst-original/target/release/typst` and with the crystalline release binary built from that commit, then from the uncommitted working tree of this package (`/dev/shm/build-pkgC/release/typst`, files listed by `git diff HEAD --stat`); the scratch sections ran from a temporary directory under `lab/typst-original/tests`, removed afterwards.

Approved on 2026-12-05 (“Continue com os erros só do cristalino”): vanilla-parity correction of element arguments and values.

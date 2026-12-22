# L0 — math/symbols
Hash do Código: 07b87e97


**Layer:** L1
**Exclusive consumer:** `01_core/src/compiler/math/symbols.rs`

## Consumer evidence

`01_core/src/compiler/math/symbols.rs:10` locates `pub fn ident_to_unicode(name: &str) -> Option<&'static str>`.
This audit locates the existing consumer; it does not establish language parity.
Historical evidence and unresolved discrepancies are archived in
`lab/results/construction/diagnostics/sanitization-remaining-compiler-history.md`.

## Pure symbol and operator classification

Preserve case-sensitive `ident_to_unicode(&str) -> Option<&'static str>` and
`shorthand_to_unicode` mappings; unknown names/forms return None, not a
fallback glyph. Preserve Greek, operator, relation, set, arrow and dotted
aliases already represented by the tables. Mathematical morphology and exact
Unicode codepoints are significant.

In particular: `product` and compatible alias `prod` map to ∏;
`integral` maps to ∫; `int` is not a symbol alias. `partial` maps to
𝜕 (U+1D715), not upright ∂; `nabla` remains ∇. Preserve omicron/digamma,
capital Greek names, NN/RR/ZZ/QQ/CC and the corrected dot and arrow forms.
Do not add aliases based only on typography or a plausible function name.

`is_math_function` identifies the existing upright function-name repertoire.
`is_single_letter_var` recognizes a single ASCII alphabetic byte, not any
Unicode word. `is_large_operator` identifies large operators including
integrals, but does not decide stacked attachments. `is_integral_char`
covers U+222B–U+2233 and U+2A0B–U+2A1C. `is_limit_function` recognizes
lim, max, min, sup, inf, limsup and liminf. Keep these distinct predicates.

The evaluator owns name precedence, call fallback and diagnostics under
`00_nucleo/prompts/core/compiler/eval/math.md`; this owner supplies lookup data
only. Attachment policy belongs to
`00_nucleo/prompts/core/compiler/math/layout/attach.md`.
Acceptance checks mappings, case sensitivity, unknown results and predicate
boundaries; table breadth is not evidence of global mathematical parity.

## Preserved ident_to_unicode mappings

| Names/forms | Unicode string |
| --- | --- |
| `"alpha"` | `α` |
| `"beta"` | `β` |
| `"gamma"` | `γ` |
| `"delta"` | `δ` |
| `"epsilon"` | `ε` |
| `"zeta"` | `ζ` |
| `"eta"` | `η` |
| `"theta"` | `θ` |
| `"iota"` | `ι` |
| `"kappa"` | `κ` |
| `"lambda"` | `λ` |
| `"mu"` | `μ` |
| `"nu"` | `ν` |
| `"xi"` | `ξ` |
| `"pi"` | `π` |
| `"rho"` | `ρ` |
| `"sigma"` | `σ` |
| `"tau"` | `τ` |
| `"upsilon"` | `υ` |
| `"phi"` | `φ` |
| `"chi"` | `χ` |
| `"psi"` | `ψ` |
| `"omega"` | `ω` |
| `"digamma"` | `ϝ` |
| `"omicron"` | `ο` |
| `"Alpha"` | `Α` |
| `"Beta"` | `Β` |
| `"Gamma"` | `Γ` |
| `"Delta"` | `Δ` |
| `"Epsilon"` | `Ε` |
| `"Theta"` | `Θ` |
| `"Lambda"` | `Λ` |
| `"Xi"` | `Ξ` |
| `"Pi"` | `Π` |
| `"Sigma"` | `Σ` |
| `"Phi"` | `Φ` |
| `"Psi"` | `Ψ` |
| `"Omega"` | `Ω` |
| `"Chi"` | `Χ` |
| `"Eta"` | `Η` |
| `"Iota"` | `Ι` |
| `"Kappa"` | `Κ` |
| `"Mu"` | `Μ` |
| `"Nu"` | `Ν` |
| `"Omicron"` | `Ο` |
| `"Rho"` | `Ρ` |
| `"Tau"` | `Τ` |
| `"Upsilon"` | `Υ` |
| `"Zeta"` | `Ζ` |
| `"sum"` | `∑` |
| `"prod"` | `∏` |
| `"product"` | `∏` |
| `"integral"` | `∫` |
| `"infty"` | `∞` |
| `"partial"` | `\u{1D715}` |
| `"nabla"` | `∇` |
| `"forall"` | `∀` |
| `"exists"` | `∃` |
| `"in"` | `∈` |
| `"notin"` | `∉` |
| `"subset"` | `⊂` |
| `"supset"` | `⊃` |
| `"union"` | `∪` |
| `"inter"` | `∩` |
| `"emptyset"` | `∅` |
| `"times"` | `×` |
| `"div"` | `÷` |
| `"pm"` | `±` |
| `"mp"` | `∓` |
| `"cdot"` | `·` |
| `"dots"` | `…` |
| `"ldots"` | `…` |
| `"cdots"` | `⋯` |
| `"vdots"` | `⋮` |
| `"ddots"` | `⋱` |
| `"approx"` | `≈` |
| `"sim"` | `∼` |
| `"cong"` | `≅` |
| `"equiv"` | `≡` |
| `"propto"` | `∝` |
| `"perp"` | `⊥` |
| `"parallel"` | `∥` |
| `"angle"` | `∠` |
| `"circ"` | `∘` |
| `"bullet"` | `•` |
| `"star"` | `★` |
| `"dagger"` | `†` |
| `"hbar"` | `ℏ` |
| `"ell"` | `ℓ` |
| `"Re"` | `ℜ` |
| `"Im"` | `ℑ` |
| `"aleph"` | `ℵ` |
| `"NN"` | `\u{2115}` |
| `"RR"` | `\u{211D}` |
| `"ZZ"` | `\u{2124}` |
| `"QQ"` | `\u{211A}` |
| `"CC"` | `\u{2102}` |

## Preserved shorthand_to_unicode mappings

| Names/forms | Unicode string |
| --- | --- |
| `"=>"` | `⇒` |
| `"==>"` | `⟹` |
| `"<=>"` | `⇔` |
| `"->>"` | `↠` |
| `"->"` | `→` |
| `"-->"` | `⟶` |
| `"<-"` | `←` |
| `"<--"` | `⟵` |
| `"<->"` | `↔` |
| `"<-->"` | `⟷` |
| `"&#124;->&#124;"` | `↦` |
| `"!="` | `≠` |
| `"<="` | `≤` |
| `">="` | `≥` |
| `"<<"` | `≪` |
| `"<<<"` | `⋘` |
| `">>"` | `≫` |
| `">>>"` | `⋙` |
| `":="` | `≔` |
| `"::="` | `⩴` |
| `"=:"` | `≕` |
| `"..."` | `…` |
| `".."` | `‥` |

Upright function names: `sin`, `cos`, `tan`, `cot`, `sec`, `csc`, `arcsin`, `arccos`, `arctan`, `sinh`, `cosh`, `tanh`, `log`, `ln`, `exp`, `lim`, `limsup`, `liminf`, `max`, `min`, `sup`, `inf`, `det`, `tr`, `rank`, `dim`, `ker`, `im`, `gcd`, `lcm`, `mod`, `div`, `Pr`, `Var`, `Cov`, `E`, `sqrt`, `root`.

## Large operators follow the Unicode math class (2026-12-22)

Measurement (base commit `183a1f077ebbc764877566ac3b338fb5739676e4` math code, release binary SHA-256 prefix `b6fa100d9fa3a8fc` built from the same math sources on `a5ea971aaa`; pinned vanilla SHA-256 prefix `e36333ee02be2066`; 2026-12-22 19:05 UTC−3), display equation alone with a 1 pt margin, page size:

| source | vanilla | base |
|---|---|---|
| `integral` | 12.99 × 26.44 pt | same as vanilla |
| `integral.inter` (U+2A19) | 12.99 × 26.44 pt | 10.97 × 14.22 pt |
| `\u{2a1b}` | 15.23 × 29.09 pt | 12.07 × 16.00 pt |
| `\u{02A0A}` | 18.21 × 17.40 pt | 13.62 × 13.00 pt |
| `bowtie.big` (U+2A1D) | 16.20 × 13.79 pt | 12.22 × 10.43 pt |
| `sum`, `product` | 17.88 × 17.40, 16.06 × 17.40 pt | same as vanilla |

Source: vanilla grows a glyph in display size when its math class is `Large` (`lab/typst-original/crates/typst-library/src/math/ir/resolve.rs:354-357`), and the default class comes from the Unicode math class table; display limits follow the same class. At base `is_large_operator` is a hand-written list of twenty characters.

Classification: language (size and limits of large operators), vanilla-parity correction; no protected contract, default or pipeline phase changes (ADR-0107, ADR-0127 continuous flow).

What must hold: `is_large_operator(c)` is true exactly when the default Unicode math class of `c` is `Large` (`01_core/src/entities/math_class.rs`, `default_math_class`).

After (uncommitted working tree on `183a1f077e`, files `00_nucleo/prompts/core/compiler/math/symbols.md` and `01_core/src/compiler/math/symbols.rs`; release binary SHA-256 prefix `a265870807290f68`, against the base binary `fe5a5e3f3fbc73a9` built from `183a1f077e`; full upstream suite, 2026-12-22 19:44 and 19:51 UTC−3): `\u{2a1b}` in display now gives 15.23 × 29.09 pt as in vanilla; `math-attach-large-operator` now matches vanilla and `math-attach-integral` loses its page-size difference (127 px left). No other test changes.

Approved on 2026-12-22 (“Continue”): vanilla-parity correction of large-operator classification, without a pipeline phase change; reviewed and approved by the user on 2026-12-22 (“Sim, aprovo”).

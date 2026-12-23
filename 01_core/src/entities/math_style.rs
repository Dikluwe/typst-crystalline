//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/entities/math_style.md
//! @prompt-hash 06120640
//! @layer L1
//! @updated 2026-05-20

use codex::styling::{to_style, MathStyle, MathVariant};

/// Família de variants math style suportadas em cristalino.
///
/// Sub-categorias:
/// - Variants glyph: afectam codepoint Unicode via `styled_chars`.
/// - Variants size: afectam `style.size` por factor multiplicativo no
///   `MathLayouter`. Não modificam codepoint (passa-through).
///
/// `bold` e `italic` são flags ortogonais aplicadas sobre `MathStyleKind`,
/// não fazem parte deste enum (vivem em `Content::MathStyled`).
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

impl MathStyleKind {
    /// `true` se este variant aplica factor de tamanho em vez de glyph.
    pub fn is_size_variant(self) -> bool {
        matches!(
            self,
            MathStyleKind::Script
                | MathStyleKind::SScript
                | MathStyleKind::Display
                | MathStyleKind::Inline
        )
    }

    /// Factor multiplicativo aplicado a `style.size` para variants size.
    /// Retorna `1.0` para variants glyph e para Display/Inline.
    pub fn size_factor(self) -> f64 {
        match self {
            MathStyleKind::Script => 0.7,
            MathStyleKind::SScript => 0.5,
            MathStyleKind::Display | MathStyleKind::Inline => 1.0,
            // intencional: variants glyph operam no plano de codepoints Unicode e mantêm size_factor identidade (1.0)
            MathStyleKind::Plain
            | MathStyleKind::SansSerif
            | MathStyleKind::Chancery
            | MathStyleKind::Roundhand
            | MathStyleKind::Fraktur
            | MathStyleKind::Monospace
            | MathStyleKind::DoubleStruck => 1.0,
        }
    }
}

/// The styled form of a character, as the language selects it.
///
/// Selection and conversion are `codex::styling`: the variant comes from the
/// kind, and an omitted `italic` follows the automatic rules of each script.
/// The result is one character, followed by a variation selector for the
/// chancery and roundhand variants. Size kinds have no variant.
pub fn styled_chars(
    c: char,
    kind: MathStyleKind,
    bold: bool,
    italic: Option<bool>,
) -> impl Iterator<Item = char> {
    let variant = match kind {
        MathStyleKind::SansSerif => Some(MathVariant::SansSerif),
        MathStyleKind::Chancery => Some(MathVariant::Chancery),
        MathStyleKind::Roundhand => Some(MathVariant::Roundhand),
        MathStyleKind::Fraktur => Some(MathVariant::Fraktur),
        MathStyleKind::Monospace => Some(MathVariant::Monospace),
        MathStyleKind::DoubleStruck => Some(MathVariant::DoubleStruck),
        MathStyleKind::Plain
        | MathStyleKind::Script
        | MathStyleKind::SScript
        | MathStyleKind::Display
        | MathStyleKind::Inline => None,
    };
    to_style(c, MathStyle::select(c, variant, bold, italic))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// First character of the styled form, with italic stated.
    fn map_glyph(c: char, kind: MathStyleKind, bold: bool, italic: bool) -> char {
        styled_chars(c, kind, bold, Some(italic)).next().unwrap_or(c)
    }

    /// Variation selector that follows the styled letter.
    fn map_glyph_vs(c: char, kind: MathStyleKind) -> Option<char> {
        styled_chars(c, kind, false, Some(false)).nth(1)
    }

    #[test]
    fn v16_math_style_examples_and_size_variants_keep_morphology() {
        assert_eq!(map_glyph('x', MathStyleKind::SansSerif, false, false), '\u{1D5D1}');
        assert_eq!(map_glyph('k', MathStyleKind::Fraktur, false, false), '\u{1D528}');
        assert_eq!(map_glyph('x', MathStyleKind::SansSerif, true, true), '\u{1D66D}');
        for kind in [
            MathStyleKind::Script,
            MathStyleKind::SScript,
            MathStyleKind::Display,
            MathStyleKind::Inline,
        ] {
            for (bold, italic) in
                [(false, false), (false, true), (true, false), (true, true)]
            {
                assert_eq!(
                    map_glyph('A', kind, bold, italic),
                    map_glyph('A', MathStyleKind::Plain, bold, italic)
                );
                assert_eq!(map_glyph_vs('A', kind), None);
            }
        }
    }

    #[test]
    fn kind_is_size_variant() {
        assert!(MathStyleKind::Script.is_size_variant());
        assert!(MathStyleKind::SScript.is_size_variant());
        assert!(MathStyleKind::Display.is_size_variant());
        assert!(MathStyleKind::Inline.is_size_variant());
        assert!(!MathStyleKind::Plain.is_size_variant());
        assert!(!MathStyleKind::DoubleStruck.is_size_variant());
    }

    #[test]
    fn kind_size_factor() {
        assert_eq!(MathStyleKind::Script.size_factor(), 0.7);
        assert_eq!(MathStyleKind::SScript.size_factor(), 0.5);
        assert_eq!(MathStyleKind::Display.size_factor(), 1.0);
        assert_eq!(MathStyleKind::Inline.size_factor(), 1.0);
        assert_eq!(MathStyleKind::Plain.size_factor(), 1.0);
        assert_eq!(MathStyleKind::Fraktur.size_factor(), 1.0);
    }

    #[test]
    fn plain_no_flags_is_noop() {
        assert_eq!(map_glyph('x', MathStyleKind::Plain, false, false), 'x');
        assert_eq!(map_glyph('A', MathStyleKind::Plain, false, false), 'A');
        assert_eq!(map_glyph('5', MathStyleKind::Plain, false, false), '5');
    }

    #[test]
    fn plain_bold_letters() {
        assert_eq!(map_glyph('A', MathStyleKind::Plain, true, false), '\u{1D400}');
        assert_eq!(map_glyph('Z', MathStyleKind::Plain, true, false), '\u{1D419}');
        assert_eq!(map_glyph('a', MathStyleKind::Plain, true, false), '\u{1D41A}');
        assert_eq!(map_glyph('z', MathStyleKind::Plain, true, false), '\u{1D433}');
    }

    #[test]
    fn plain_italic_letters_with_h_exception() {
        assert_eq!(map_glyph('A', MathStyleKind::Plain, false, true), '\u{1D434}');
        assert_eq!(map_glyph('a', MathStyleKind::Plain, false, true), '\u{1D44E}');
        assert_eq!(map_glyph('h', MathStyleKind::Plain, false, true), '\u{210E}');
    }

    #[test]
    fn double_struck_with_exceptions() {
        assert_eq!(
            map_glyph('A', MathStyleKind::DoubleStruck, false, false),
            '\u{1D538}'
        );
        assert_eq!(
            map_glyph('B', MathStyleKind::DoubleStruck, false, false),
            '\u{1D539}'
        );
        assert_eq!(map_glyph('C', MathStyleKind::DoubleStruck, false, false), '\u{2102}');
        assert_eq!(map_glyph('H', MathStyleKind::DoubleStruck, false, false), '\u{210D}');
        assert_eq!(map_glyph('N', MathStyleKind::DoubleStruck, false, false), '\u{2115}');
        assert_eq!(map_glyph('P', MathStyleKind::DoubleStruck, false, false), '\u{2119}');
        assert_eq!(map_glyph('Q', MathStyleKind::DoubleStruck, false, false), '\u{211A}');
        assert_eq!(map_glyph('R', MathStyleKind::DoubleStruck, false, false), '\u{211D}');
        assert_eq!(map_glyph('Z', MathStyleKind::DoubleStruck, false, false), '\u{2124}');
        assert_eq!(
            map_glyph('x', MathStyleKind::DoubleStruck, false, false),
            '\u{1D569}'
        );
    }

    #[test]
    fn fraktur_with_exceptions() {
        assert_eq!(map_glyph('A', MathStyleKind::Fraktur, false, false), '\u{1D504}');
        assert_eq!(map_glyph('C', MathStyleKind::Fraktur, false, false), '\u{212D}');
        assert_eq!(map_glyph('H', MathStyleKind::Fraktur, false, false), '\u{210C}');
        assert_eq!(map_glyph('I', MathStyleKind::Fraktur, false, false), '\u{2111}');
        assert_eq!(map_glyph('R', MathStyleKind::Fraktur, false, false), '\u{211C}');
        assert_eq!(map_glyph('Z', MathStyleKind::Fraktur, false, false), '\u{2128}');
        assert_eq!(map_glyph('k', MathStyleKind::Fraktur, false, false), '\u{1D528}');
    }

    #[test]
    fn chancery_with_exceptions() {
        assert_eq!(map_glyph('A', MathStyleKind::Chancery, false, false), '\u{1D49C}');
        assert_eq!(map_glyph('B', MathStyleKind::Chancery, false, false), '\u{212C}');
        assert_eq!(map_glyph('H', MathStyleKind::Chancery, false, false), '\u{210B}');
        assert_eq!(map_glyph('e', MathStyleKind::Chancery, false, false), '\u{212F}');
        assert_eq!(map_glyph('g', MathStyleKind::Chancery, false, false), '\u{210A}');
        assert_eq!(map_glyph('a', MathStyleKind::Chancery, false, false), '\u{1D4B6}');
    }

    #[test]
    fn sans_serif_combinations() {
        assert_eq!(map_glyph('A', MathStyleKind::SansSerif, false, false), '\u{1D5A0}');
        assert_eq!(map_glyph('A', MathStyleKind::SansSerif, true, false), '\u{1D5D4}');
        assert_eq!(map_glyph('A', MathStyleKind::SansSerif, false, true), '\u{1D608}');
        assert_eq!(map_glyph('A', MathStyleKind::SansSerif, true, true), '\u{1D63C}');
    }

    #[test]
    fn monospace_letters_and_digits() {
        assert_eq!(map_glyph('A', MathStyleKind::Monospace, false, false), '\u{1D670}');
        assert_eq!(map_glyph('z', MathStyleKind::Monospace, false, false), '\u{1D6A3}');
        assert_eq!(map_glyph('0', MathStyleKind::Monospace, false, false), '\u{1D7F6}');
        assert_eq!(map_glyph('9', MathStyleKind::Monospace, false, false), '\u{1D7FF}');
    }

    #[test]
    fn double_struck_digits() {
        assert_eq!(
            map_glyph('0', MathStyleKind::DoubleStruck, false, false),
            '\u{1D7D8}'
        );
        assert_eq!(
            map_glyph('7', MathStyleKind::DoubleStruck, false, false),
            '\u{1D7DF}'
        );
    }

    #[test]
    fn sans_serif_digits() {
        assert_eq!(map_glyph('0', MathStyleKind::SansSerif, false, false), '\u{1D7E2}');
        assert_eq!(map_glyph('0', MathStyleKind::SansSerif, true, false), '\u{1D7EC}');
    }

    #[test]
    fn plain_bold_digits() {
        assert_eq!(map_glyph('0', MathStyleKind::Plain, true, false), '\u{1D7CE}');
        assert_eq!(map_glyph('9', MathStyleKind::Plain, true, false), '\u{1D7D7}');
    }

    #[test]
    fn size_variants_passthrough() {
        assert_eq!(map_glyph('x', MathStyleKind::Script, false, false), 'x');
        assert_eq!(map_glyph('A', MathStyleKind::Script, true, false), '\u{1D400}');
        assert_eq!(map_glyph('x', MathStyleKind::SScript, false, false), 'x');
        assert_eq!(map_glyph('5', MathStyleKind::SScript, false, false), '5');
    }

    #[test]
    fn non_ascii_passthrough() {
        assert_eq!(map_glyph('+', MathStyleKind::Fraktur, false, false), '+');
        assert_eq!(map_glyph(' ', MathStyleKind::DoubleStruck, false, false), ' ');
        // P809 — 'α' com kind Plain deixou de ser passthrough (Greek coberto);
        // 'ϑ' (forma de símbolo) e '∇' (kind não-Plain) continuam.
        assert_eq!(map_glyph('ϑ', MathStyleKind::Plain, true, false), '\u{1D6DD}');
        assert_eq!(map_glyph('∇', MathStyleKind::DoubleStruck, false, false), '∇');
    }

    #[test]
    fn roundhand_aliases_bold_script() {
        // P812-C — REFUTADO por medição: o L0 pré-P812 dizia "Roundhand =
        // Bold Script", mas codex `to_roundhand = to_script + VS2(U+FE01)`
        // — `scr` usa os MESMOS codepoints de `cal` (script), diferenciados
        // pelo variation selector. `scr` non-bold = script block (não bold).
        assert_eq!(
            map_glyph('A', MathStyleKind::Roundhand, false, false),
            map_glyph('A', MathStyleKind::Chancery, false, false),
        );
        // Com bold: ambos vão para o bloco bold-script.
        assert_eq!(
            map_glyph('A', MathStyleKind::Roundhand, true, false),
            map_glyph('A', MathStyleKind::Chancery, true, false),
        );
    }

    #[test]
    fn p812c_scr_usa_bloco_script_nao_bold_script() {
        // P812-C — paridade codex medida: `$scr(A)$` → script block
        // (U+1D49C para 'A'), NÃO bold-script (U+1D4D0). Excepções
        // letterlike partilhadas com cal: `$scr(L)$` → ℒ U+2112.
        assert_eq!(map_glyph('A', MathStyleKind::Roundhand, false, false), '\u{1D49C}');
        assert_eq!(map_glyph('L', MathStyleKind::Roundhand, false, false), '\u{2112}');
        assert_eq!(map_glyph('B', MathStyleKind::Roundhand, false, false), '\u{212C}');
        assert_eq!(map_glyph('g', MathStyleKind::Roundhand, false, false), '\u{210A}');
    }

    #[test]
    fn p812c_variation_selectors_cal_scr() {
        // P812-C — codex `to_chancery`/`to_roundhand`: VS1 (U+FE00) após
        // cada letra latina de `cal`, VS2 (U+FE01) para `scr`, independente
        // de bold. Não-latinos (dígitos) não levam selector.
        assert_eq!(map_glyph_vs('A', MathStyleKind::Chancery), Some('\u{FE00}'));
        assert_eq!(map_glyph_vs('L', MathStyleKind::Chancery), Some('\u{FE00}'));
        assert_eq!(map_glyph_vs('A', MathStyleKind::Roundhand), Some('\u{FE01}'));
        assert_eq!(map_glyph_vs('L', MathStyleKind::Roundhand), Some('\u{FE01}'));
        assert_eq!(map_glyph_vs('5', MathStyleKind::Chancery), None);
        assert_eq!(map_glyph_vs('5', MathStyleKind::Roundhand), None);
        assert_eq!(map_glyph_vs('A', MathStyleKind::Fraktur), None);
        assert_eq!(map_glyph_vs('A', MathStyleKind::Plain), None);
    }

    // ── P809 — Greek + itálico por defeito ───────────────────────────────

    #[test]
    fn p809_greek_lowercase_italic_contiguo() {
        // Bloco contíguo na ordem alfabética grega (inclui ς/σ adjacentes).
        assert_eq!(map_glyph('α', MathStyleKind::Plain, false, true), '\u{1D6FC}');
        assert_eq!(map_glyph('β', MathStyleKind::Plain, false, true), '\u{1D6FD}');
        assert_eq!(map_glyph('ρ', MathStyleKind::Plain, false, true), '\u{1D70C}');
        assert_eq!(map_glyph('ς', MathStyleKind::Plain, false, true), '\u{1D70D}');
        assert_eq!(map_glyph('σ', MathStyleKind::Plain, false, true), '\u{1D70E}');
        assert_eq!(map_glyph('ω', MathStyleKind::Plain, false, true), '\u{1D714}');
    }

    #[test]
    fn p809_greek_uppercase_só_com_modificador() {
        // Maiúsculas: sem flags é no-op (upright por defeito — medido ΓΔΩ𝛼);
        // com italic/bold explícito mapeia para o bloco correspondente.
        assert_eq!(map_glyph('Γ', MathStyleKind::Plain, false, false), 'Γ');
        assert_eq!(map_glyph('Γ', MathStyleKind::Plain, false, true), '\u{1D6E4}');
        assert_eq!(map_glyph('Ω', MathStyleKind::Plain, false, true), '\u{1D6FA}');
        assert_eq!(map_glyph('Δ', MathStyleKind::Plain, true, false), '\u{1D6AB}');
        assert_eq!(map_glyph('Σ', MathStyleKind::Plain, false, true), '\u{1D6F4}');
    }

    #[test]
    fn p809_greek_bold_e_bold_italic_lowercase() {
        assert_eq!(map_glyph('α', MathStyleKind::Plain, true, false), '\u{1D6C2}');
        assert_eq!(map_glyph('α', MathStyleKind::Plain, true, true), '\u{1D736}');
        assert_eq!(map_glyph('ω', MathStyleKind::Plain, true, true), '\u{1D74E}');
    }

    #[test]
    fn p809_greek_outros_kinds_passthrough() {
        // Scope-out registado: Greek com kind não-Plain não mapeia.
        assert_eq!(map_glyph('α', MathStyleKind::Fraktur, false, false), 'α');
        assert_eq!(map_glyph('α', MathStyleKind::DoubleStruck, false, false), 'α');
    }

    /// **P964** — formas de símbolo gregas e ∂ no plano itálico math
    /// (escopo-out de P809 revogado — medido no vanilla, ToUnicode real:
    /// ϵ→𝜖, ϑ→𝜗, ϖ→𝜘, ϕ→𝜙, ϱ→𝜚, ϰ→𝜅, ∂→𝜕; o vanilla NÃO mapeia
    /// ϐ/Ϝ/ϝ/ϴ/∇ — guardas incluídos). Fonte canónica: codex `styling.rs`.
    #[test]
    fn p964_greek_variantes_e_partial_no_plano_italico() {
        assert_eq!(map_glyph('ϵ', MathStyleKind::Plain, false, true), '\u{1D716}');
        assert_eq!(map_glyph('ϑ', MathStyleKind::Plain, false, true), '\u{1D717}');
        assert_eq!(map_glyph('ϖ', MathStyleKind::Plain, false, true), '\u{1D71B}');
        assert_eq!(map_glyph('ϕ', MathStyleKind::Plain, false, true), '\u{1D719}');
        assert_eq!(map_glyph('ϱ', MathStyleKind::Plain, false, true), '\u{1D71A}');
        assert_eq!(map_glyph('ϰ', MathStyleKind::Plain, false, true), '\u{1D718}');
        assert_eq!(map_glyph('∂', MathStyleKind::Plain, false, true), '\u{1D715}');
        // ϐ has no italic form; ∇ takes italic only when it is asked for.
        assert_eq!(map_glyph('ϐ', MathStyleKind::Plain, false, true), 'ϐ');
        assert_eq!(map_glyph('∇', MathStyleKind::Plain, false, true), '\u{1D6FB}');
    }

    #[test]
    fn automatic_italic_covers_latin_and_lowercase_greek_only() {
        let auto = |c| styled_chars(c, MathStyleKind::Plain, false, None).next();
        for c in ['x', 'Z', 'α', 'ω', 'ϵ', 'ϑ', 'ϖ', 'ϕ', 'ϱ', 'ϰ', '∂'] {
            assert_ne!(auto(c), Some(c), "{c} is italic by default");
        }
        for c in ['ϐ', 'ϝ', 'ϴ', '∇', 'Γ', '5', '+'] {
            assert_eq!(auto(c), Some(c), "{c} stays upright");
        }
    }

    #[test]
    fn kind_traits() {
        let a = MathStyleKind::Plain;
        let b = a;
        assert_eq!(a, b);
        assert_ne!(MathStyleKind::Plain, MathStyleKind::DoubleStruck);
        use std::collections::HashSet;
        let mut s: HashSet<MathStyleKind> = HashSet::new();
        s.insert(MathStyleKind::Plain);
        assert!(s.contains(&MathStyleKind::Plain));
    }
}

//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/math/layout/spacing.md
//! @prompt-hash f122af85
//! @layer L1
//! @updated 2026-10-17
//!
//! Espaçamento automático inter-símbolo por `MathClass` — P772y. Paridade
//! `math/ir/process.rs::spacing()` + `math/mod.rs` (THIN/MEDIUM/THICK)
//! (vanilla). Fora de escopo (registado, não silencioso): a condição
//! "unless in script size" de cada regra vanilla (cristalino não tem um
//! `MathSize` discreto — só um `script_percent_scale_down` contínuo
//! aplicado ad-hoc em `attach.rs`/`frac.rs`/`root.rs`) e a regra "spaced
//! frames" (`#h()` explícito dentro de math, que no vanilla devolve o
//! espaço textual em vez da tabela de classes).

use crate::entities::content::Content;
use crate::entities::math_class::{default_math_class, MathClass};

/// Em units — paridade `math/mod.rs` (vanilla).
const THIN: f64 = 1.0 / 6.0;
const MEDIUM: f64 = 2.0 / 9.0;
const THICK: f64 = 5.0 / 18.0;

/// Classe base de um nó `Content` matemático, antes da assimetria de
/// delimitadores e da promoção Vary→Binary. Composite nodes (frac, attach,
/// root, matrix, cases, accent, cancel, underover, op) usam `Normal` —
/// paridade com o vanilla, que não define `class` explícito nesses
/// elementos (fallback `unwrap_or(MathClass::Normal)`).
fn base_math_class(content: &Content) -> MathClass {
    match content {
        Content::Source(e) => base_math_class(&e.body),
        Content::ShowRecipe(e) => base_math_class(&e.body),
        Content::Located(e) => base_math_class(&e.body),
        Content::Realized(e) => base_math_class(&e.visual),
        Content::MathIdent(name) => {
            crate::compiler::math::symbols::ident_to_unicode(name)
                .unwrap_or(name.as_str())
                .chars()
                .next()
                .and_then(default_math_class)
                .unwrap_or(MathClass::Alphabetic)
        }
        Content::Symbol(text) | Content::MathText(text) => text
            .chars()
            .next()
            .and_then(default_math_class)
            .unwrap_or(MathClass::Normal),
        Content::MathStyled(m) => base_math_class(&m.body),
        Content::MathLr(e) => match lr_group_material(&e.body).as_deref() {
            Some([single]) => base_math_class(single),
            Some([]) | None => base_math_class(&e.body),
            Some([..]) => MathClass::Normal,
        },
        Content::MathStretch(e) => base_math_class(&e.body),
        Content::MathMid(_) => MathClass::Relation,
        Content::MathOverbrace(e) => base_math_class(&e.body),
        Content::MathUnderbrace(e) => base_math_class(&e.body),
        Content::MathUnderbracket(e) => base_math_class(&e.body),
        Content::MathUnderparen(e) => base_math_class(&e.body),
        Content::MathUndershell(e) => base_math_class(&e.body),
        Content::MathOverbracket(e) => base_math_class(&e.body),
        Content::MathOverparen(e) => base_math_class(&e.body),
        Content::MathOvershell(e) => base_math_class(&e.body),
        Content::MathClassOverride(e) => e.class,
        // **P992** — `limits()`/`scripts()` não afectam classe/espaçamento
        // (transparente, ao contrário de `MathClassOverride`).
        Content::MathLimitsOverride(e) => base_math_class(&e.body),
        Content::MathUnderline(e) => base_math_class(&e.body),
        Content::MathOverline(e) => base_math_class(&e.body),
        // **P907 Parte B** — `Content::MathOp` (`min`/`max`/`lim`/`sin`/etc,
        // via `make_math_module`) é sempre `MathClass::Large` no vanilla
        // (`math/ir/resolve.rs::resolve_op`, `item.set_class(MathClass::
        // Large)` incondicional — a flag `limits` não afecta a classe, só
        // `Limits::Display`/`Never`). Sem este braço, caía no catch-all
        // `Normal` e a regra "(Large, _) => THIN" nunca disparava —
        // `min f(x)` sem espaço (achado de P903, `spacing.md`).
        Content::MathOp(_) => MathClass::Large,
        // **P907 Parte B** — `Content::MathAttach` herda a classe do seu
        // `base` (paridade `ScriptsItem::create`, vanilla, doc explícita
        // "The resulting item inherits its math class from the base") —
        // necessário para `min_(x)` (MathOp com subscrito) continuar
        // `Large`, não `Normal`. Recursivo: cobre também `x^2` (herda
        // Alphabetic de `x`) e `sum_(i=1)^n` (herda Large de `∑`).
        Content::MathAttach(e) => base_math_class(&e.base),
        Content::MathPrimes(_) => MathClass::Normal,
        // **P903** — texto literal entre aspas (`"texto"` bare em modo math,
        // produzido por `value_to_display_content(Value::Str)` →
        // `Content::Text`, distinto de `Content::MathText`) tem classe
        // `Alphabetic` no vanilla (`math/ir/item.rs::TextItem::create`,
        // comentário "The resulting item is spaced and has alphabetic math
        // class") — não `Normal` (o que caía aqui antes, via `_`). A classe
        // sozinha não basta para o espaçamento (ver `compute_gaps`, achado
        // do "spaced" flag do vanilla), mas é necessária para as regras que
        // já existem (Punctuation/Relation/Binary/Large) tratarem texto
        // literal correctamente quando adjacente a esses.
        Content::Text(text) => {
            if text.chars().count() == 1 {
                text.chars()
                    .next()
                    .and_then(default_math_class)
                    .unwrap_or(MathClass::Alphabetic)
            } else {
                MathClass::Alphabetic
            }
        }
        Content::Styled(styled) => base_math_class(&styled.body),
        Content::Equation(e) => base_math_class(&e.body),
        Content::Sequence(items) if !items.is_empty() => base_math_class(&items[0]),
        Content::MathSequence(items) if !items.is_empty() => base_math_class(&items[0]),
        // intencional: composite nodes (frac, root, matrix, cases, accent, cancel, underover) e elementos fora de math usam MathClass::Normal per vanilla
        Content::Empty
        | Content::Space
        | Content::SpaceFromNewline
        | Content::Parbreak
        | Content::Sequence(_)
        | Content::Par { .. }
        | Content::PageRun(_)
        | Content::Heading(_)
        | Content::Title(_)
        | Content::Strong(_)
        | Content::Emph(_)
        | Content::Raw(_)
        | Content::ListItem(_)
        | Content::EnumItem(_)
        | Content::Link(_)
        | Content::MathSequence(_)
        | Content::MathFrac(_)
        | Content::MathRoot(_)
        | Content::MathDelimited(_)
        | Content::MathAlignPoint(_)
        | Content::Linebreak(_)
        | Content::MathMatrix(_)
        | Content::MathVec(_)
        | Content::MathCases(_)
        | Content::MathAccent(_)
        | Content::MathCancel(_)
        | Content::MathUnderover(_)
        | Content::Label(_)
        | Content::Ref(_)
        | Content::CounterDisplay(_)
        | Content::CounterUpdate(_)
        | Content::Outline(_)
        | Content::OutlineEntry(_)
        | Content::Figure(_)
        | Content::FigureCaption(_)
        | Content::Image(_)
        | Content::Shape(_)
        | Content::Curve(_)
        | Content::Transform(_)
        | Content::Grid(_)
        | Content::GridHeader(_)
        | Content::GridFooter(_)
        | Content::GridCell(_)
        | Content::SetPage(_)
        | Content::Align(_)
        | Content::Place(_)
        | Content::Flush(_)
        | Content::Divider(_)
        | Content::Terms(_)
        | Content::TermItem(_)
        | Content::Quote(_)
        | Content::Document { .. }
        | Content::Asset { .. }
        | Content::SmartQuote(_)
        | Content::Underline(_)
        | Content::Strike(_)
        | Content::Overline(_)
        | Content::SmallCaps { .. }
        | Content::Pad(_)
        | Content::Hide(_)
        | Content::HSpace(_)
        | Content::VSpace(_)
        | Content::Pagebreak(_)
        | Content::Colbreak(_)
        | Content::Stack(_)
        | Content::Boxed(_)
        | Content::Block(_)
        | Content::TableCell(_)
        | Content::Bibliography(_)
        | Content::Cite(_)
        | Content::Footnote(_)
        | Content::FootnoteEntry(_)
        | Content::TableHeader(_)
        | Content::TableFooter(_)
        | Content::GridHLine(_)
        | Content::GridVLine(_)
        | Content::TableHLine(_)
        | Content::TableVLine(_)
        | Content::Table(_)
        | Content::Repeat(_)
        | Content::Columns(_)
        | Content::Metadata(_)
        | Content::State(_)
        | Content::StateUpdate(_)
        | Content::StateDisplay(_)
        | Content::CounterDisplayCallback(_)
        | Content::PdfAttach(_)
        | Content::PdfArtifact(_)
        | Content::ContextBlock(_)
        | Content::Dynamic(_)
        | Content::HtmlElem(_)
        | Content::HtmlFrame(_) => MathClass::Normal,
    }
}

/// `(lclass, rclass)` efectivos de um nó, para efeitos de espaçamento.
/// Paridade `MathItem::lclass()/rclass()` (vanilla `math/ir/item.rs`):
/// idênticos a `.class()` excepto em `MathDelimited`, onde a assimetria
/// abertura/fecho aplica sempre (cristalino não tem o caso `Fenced`
/// opcional do vanilla — os dois delimitadores estão sempre presentes).
pub(super) fn is_default_ignorable_symbol(content: &Content) -> bool {
    use icu_properties::props::DefaultIgnorableCodePoint;
    use icu_properties::CodePointSetDataBorrowed;
    const IGNORABLE: CodePointSetDataBorrowed =
        CodePointSetDataBorrowed::new::<DefaultIgnorableCodePoint>();
    if let Content::Styled(styled) = content.source_body() {
        return is_default_ignorable_symbol(&styled.body);
    }
    let (Content::Symbol(text) | Content::MathIdent(text)) = content.source_body() else {
        return false;
    };
    !text.is_empty() && text.chars().all(|c| IGNORABLE.contains(c))
}

fn lr_group_material(body: &Content) -> Option<Vec<&Content>> {
    let Content::MathSequence(items) = body.source_body() else {
        return None;
    };
    Some(
        items
            .iter()
            .filter(|item| !is_default_ignorable_symbol(item))
            .collect(),
    )
}

fn lr_group_classes(body: &Content) -> (MathClass, MathClass) {
    let Some(material) = lr_group_material(body) else {
        return node_math_class(body);
    };
    let (Some(first), Some(last)) = (material.first(), material.last()) else {
        return node_math_class(body);
    };
    if material.len() < 2 {
        return node_math_class(first);
    }
    let delimiter = |class: MathClass| {
        matches!(class, MathClass::Opening | MathClass::Closing | MathClass::Fence)
    };
    (
        if delimiter(node_math_class(first).0) {
            MathClass::Opening
        } else {
            MathClass::Normal
        },
        if delimiter(node_math_class(last).1) {
            MathClass::Closing
        } else {
            MathClass::Normal
        },
    )
}

pub(super) fn node_math_class(content: &Content) -> (MathClass, MathClass) {
    match content {
        Content::MathLr(e) => lr_group_classes(&e.body),
        Content::MathStretch(e) => node_math_class(&e.body),
        Content::MathMid(_) => (MathClass::Relation, MathClass::Relation),
        Content::MathOverbrace(e) => node_math_class(&e.body),
        Content::MathUnderbrace(e) => node_math_class(&e.body),
        Content::MathUnderbracket(e) => node_math_class(&e.body),
        Content::MathUnderparen(e) => node_math_class(&e.body),
        Content::MathUndershell(e) => node_math_class(&e.body),
        Content::MathOverbracket(e) => node_math_class(&e.body),
        Content::MathOverparen(e) => node_math_class(&e.body),
        Content::MathOvershell(e) => node_math_class(&e.body),
        Content::MathPrimes(_) => (MathClass::Normal, MathClass::Normal),
        Content::MathDelimited(e) => {
            let l = if matches!(e.open, '|' | '‖' | '∥') {
                MathClass::Fence
            } else {
                MathClass::Opening
            };
            let r = if matches!(e.close, '|' | '‖' | '∥') {
                MathClass::Fence
            } else {
                MathClass::Closing
            };
            (l, r)
        }
        Content::Styled(styled) => node_math_class(&styled.body),
        Content::Equation(e) => node_math_class(&e.body),
        Content::Sequence(items) if !items.is_empty() => {
            let (l, _) = node_math_class(items.first().unwrap());
            let (_, r) = node_math_class(items.last().unwrap());
            (l, r)
        }
        Content::MathSequence(items) if !items.is_empty() => {
            let (l, _) = node_math_class(items.first().unwrap());
            let (_, r) = node_math_class(items.last().unwrap());
            (l, r)
        }
        // **P1135** — `mat`/`vec` é um FencedItem no vanilla. A classe
        // efectiva de cada borda vem da presença do delimitador, não da
        // classe Normal do corpo composto.
        Content::MathMatrix(e) => (
            if e.delim.0.is_some() { MathClass::Opening } else { MathClass::Normal },
            if e.delim.1.is_some() { MathClass::Closing } else { MathClass::Normal },
        ),
        Content::MathVec(e) => (
            if e.delim.0 != '\0' { MathClass::Opening } else { MathClass::Normal },
            if e.delim.1 != '\0' { MathClass::Closing } else { MathClass::Normal },
        ),
        Content::MathUnderline(e) => node_math_class(&e.body),
        Content::MathOverline(e) => node_math_class(&e.body),
        other => {
            let class = base_math_class(other);
            (class, class)
        }
    }
}

#[cfg(test)]
pub(crate) fn p1437_boundary_classes(content: &Content) -> (MathClass, MathClass) {
    node_math_class(content)
}

#[cfg(test)]
pub(crate) fn p1439_boundary_classes(content: &Content) -> (MathClass, MathClass) {
    node_math_class(content)
}

#[cfg(test)]
pub(crate) fn p1448_boundary_classes(content: &Content) -> (MathClass, MathClass) {
    node_math_class(content)
}

#[cfg(test)]
pub(crate) fn p1449_boundary_classes(content: &Content) -> (MathClass, MathClass) {
    node_math_class(content)
}

#[cfg(test)]
pub(crate) fn p1450_boundary_classes(content: &Content) -> (MathClass, MathClass) {
    node_math_class(content)
}

#[cfg(test)]
pub(crate) fn p1451_boundary_classes(content: &Content) -> (MathClass, MathClass) {
    node_math_class(content)
}

#[cfg(test)]
pub(crate) fn p1440_boundary_classes(content: &Content) -> (MathClass, MathClass) {
    node_math_class(content)
}

#[cfg(test)]
pub(crate) fn p1441_boundary_classes(content: &Content) -> (MathClass, MathClass) {
    node_math_class(content)
}

#[cfg(test)]
pub(crate) fn p1442_boundary_classes(content: &Content) -> (MathClass, MathClass) {
    node_math_class(content)
}

#[cfg(test)]
pub(crate) fn p1443_boundary_classes(content: &Content) -> (MathClass, MathClass) {
    node_math_class(content)
}

#[cfg(test)]
pub(crate) fn p1444_boundary_classes(content: &Content) -> (MathClass, MathClass) {
    (base_math_class(content), node_math_class(content).1)
}

#[cfg(test)]
pub(crate) fn p1436_boundary_classes(content: &Content) -> (MathClass, MathClass) {
    node_math_class(content)
}

/// Promove `MathClass::Vary` para `MathClass::Binary` quando precedido por
/// um item cuja `rclass` é `Normal | Alphabetic | Closing | Fence` — uso
/// como operador binário (`a+b`) em vez de prefixo unário (`-x`). Paridade
/// `process.rs` (vanilla), condição sobre `prev.class()`.
pub(super) fn promote_vary(
    class: MathClass,
    prev_rclass: Option<MathClass>,
) -> MathClass {
    if class == MathClass::Vary
        && matches!(
            prev_rclass,
            Some(
                MathClass::Normal
                    | MathClass::Alphabetic
                    | MathClass::Closing
                    | MathClass::Fence
            )
        )
    {
        MathClass::Binary
    } else {
        class
    }
}

/// Espaço extra (pt) entre dois nós adjacentes, dado o `rclass` efectivo do
/// nó à esquerda e o `lclass` efectivo do nó à direita, ou `None` se
/// nenhuma regra explícita de classe se aplica (caiu no catch-all — **P903**:
/// distinto de "aplica-se uma regra e o resultado é 0.0", usado por
/// `compute_gaps` para decidir se o fallback de "item espaçado" do vanilla
/// (`is_spaced()`, ver comentário em `compute_gaps`) ainda pode intervir).
/// Paridade `math/ir/process.rs::spacing()` (vanilla) — ordem dos ramos é
/// significativa (primeiro match ganha, tal como o vanilla).
pub(super) fn spacing_between_class(
    l_rclass: MathClass,
    r_lclass: MathClass,
    size_pt: f64,
) -> Option<f64> {
    use MathClass::*;
    match (l_rclass, r_lclass) {
        // Sem espaço antes de pontuação; thin depois de pontuação.
        (_, Punctuation) => Some(0.0),
        (Punctuation, _) => Some(THIN * size_pt),

        // Sem espaço depois de abertura / antes de fecho.
        (Opening, _) | (_, Closing) => Some(0.0),

        // Thick à volta de relações, excepto entre duas relações seguidas.
        (Relation, Relation) => Some(0.0),
        (Relation, _) => Some(THICK * size_pt),
        (_, Relation) => Some(THICK * size_pt),

        // Espaçamento à volta de operadores binários: Medium dos dois lados (paridade vanilla)
        (Binary, _) => Some(MEDIUM * size_pt),
        (_, Binary) => Some(MEDIUM * size_pt),

        // Thin à volta de operadores grandes, excepto antes de abertura/fence.
        (Large, Opening) | (Large, Fence) => Some(0.0),
        (Large, _) => Some(THIN * size_pt),
        (_, Large) => Some(THIN * size_pt),

        _ => None,
    }
}

/// Espaço extra (pt) entre dois nós adjacentes — versão pública que
/// preserva a assinatura/comportamento pré-P903 (catch-all vira `0.0`).
/// Usada onde só a classe importa, não se uma regra explícita de facto
/// disparou (ver `spacing_between_class`, usada directamente por
/// `compute_gaps` para o fallback de item espaçado).
#[cfg(test)]
pub(super) fn spacing_between(
    l_rclass: MathClass,
    r_lclass: MathClass,
    size_pt: f64,
) -> f64 {
    spacing_between_class(l_rclass, r_lclass, size_pt).unwrap_or(0.0)
}

/// Calcula os `n - 1` espaços entre `n` nós adjacentes de uma sequência
/// matemática, aplicando promoção Vary→Binary sequencialmente (rclass do
/// nó anterior, já promovido, alimenta a decisão do nó seguinte).
///
/// `in_script` (**P891**) — `true` quando toda a sequência está dentro de
/// um script (sub/super-índice) de `MathAttach` (`TextStyle::math_script`).
/// Paridade `process.rs::spacing()` vanilla, condição "unless in script
/// size": quando verdadeiro, nenhuma regra de `spacing_between` é aplicada
/// — todos os gaps são 0 (suprime por completo, não reduz).
///
/// `text_space_pt` (**P903**) — largura (pt) de um espaço de texto normal
/// no estilo/tamanho actual (medida via `FontMetrics::advance(" ", ...)`
/// pelo caller, `layout_sequence`; não um valor hardcoded). Paridade
/// vanilla (`math/ir/item.rs::TextItem::create`, `.with_spaced(true)` +
/// `process.rs::spacing()`, ramo `_ if (l.is_spaced() || r.is_spaced()) =>
/// return space`): texto literal entre aspas (`Content::Text`) é um "item
/// espaçado" — quando NENHUMA regra explícita de classe se aplica (`(pr, l)`
/// cai no catch-all de `spacing_between_class`, não apenas "resulta em
/// 0.0" — a distinção importa: pontuação/abertura/fecho têm regras
/// explícitas que **querem** 0.0 e continuam a ganhar, tal como no
/// vanilla, onde a prioridade do match decide antes do `is_spaced()` ser
/// sequer consultado) e um dos dois lados é `Content::Text`, usa-se
/// `text_space_pt` em vez de 0.0.
pub(super) fn compute_gaps(
    nodes: &[Content],
    size_pt: f64,
    in_script: bool,
    text_space_pt: f64,
) -> Vec<f64> {
    let mut gaps = Vec::with_capacity(nodes.len().saturating_sub(1));
    let mut prev_rclass: Option<MathClass> = None;
    let mut prev_is_spaced = false;
    let mut has_prev_node = false;

    let mut source_space = false;
    for node in nodes {
        if matches!(node, Content::Space) {
            source_space = has_prev_node;
            continue;
        }
        if matches!(node, Content::HSpace(_)) {
            if has_prev_node {
                gaps.push(0.0);
            }
            has_prev_node = true;
            prev_rclass = None;
            prev_is_spaced = false;
            source_space = false;
            continue;
        }
        let (raw_l, raw_r) = node_math_class(node);
        let l = promote_vary(raw_l, prev_rclass);
        // Item não-fenced (a esmagadora maioria): lclass == rclass == class,
        // logo a promoção do lclass aplica-se igualmente ao rclass efectivo.
        // `MathDelimited` é sempre assimétrico (raw_l != raw_r) e nunca é
        // `Vary`, portanto nunca é promovido — `r` fica com o raw original.
        let r = if raw_l == raw_r { l } else { raw_r };
        // **P907 Parte A** — `is_spaced()` do vanilla (`math/ir/item.rs`):
        // `class() == Fence` é SEMPRE "spaced", incondicionalmente (`|` como
        // fence/"mid"/"tal que" — não o delimitador de `abs(x)`, que é
        // `MathDelimited`/Opening+Closing, já coberto por regra explícita
        // acima e não afectado). `Content::Text` continua o outro gatilho
        // (P903). Achado registado em P825, reconfirmado em P903.
        let is_spaced = is_external_item(node)
            || raw_l == MathClass::Fence
            || raw_r == MathClass::Fence;

        if has_prev_node {
            // No vanilla, o tamanho Script guarda apenas os braços de
            // pontuação/relação/binário. Abertura/fecho e Large são
            // incondicionais, e o fallback `is_spaced()` vem depois deles.
            let class_gap = if let Some(pr) = prev_rclass {
                if in_script {
                    use MathClass::*;
                    match (pr, l) {
                        (_, Punctuation) => Some(0.0),
                        (Opening, _) | (_, Closing) => Some(0.0),
                        (Relation, Relation) => Some(0.0),
                        (Large, Opening) | (Large, Fence) => Some(0.0),
                        (Large, _) | (_, Large) => Some(THIN * size_pt),
                        _ => None,
                    }
                } else {
                    spacing_between_class(pr, l, size_pt)
                }
            } else {
                Some(0.0)
            };
            let gap = match class_gap {
                Some(v) => v,
                None => {
                    if source_space && (prev_is_spaced || is_spaced) {
                        text_space_pt
                    } else {
                        0.0
                    }
                }
            };
            gaps.push(gap);
        }
        source_space = false;
        has_prev_node = true;
        prev_rclass = Some(r);
        prev_is_spaced = is_spaced;
    }

    gaps
}

pub(super) fn effective_classes(nodes: &[Content]) -> Vec<(MathClass, MathClass)> {
    let mut classes = Vec::with_capacity(nodes.len());
    let mut prev_rclass: Option<MathClass> = None;
    for node in nodes {
        if matches!(node, Content::Space) {
            continue;
        }
        if matches!(node, Content::HSpace(_)) {
            classes.push((MathClass::Space, MathClass::Space));
            prev_rclass = None;
            continue;
        }
        let (raw_l, raw_r) = node_math_class(node);
        let l = promote_vary(raw_l, prev_rclass);
        let r = if raw_l == raw_r { l } else { raw_r };
        classes.push((l, r));
        prev_rclass = Some(r);
    }
    classes
}

pub(super) fn may_be_spaced(content: &Content) -> bool {
    let (left, right) = node_math_class(content);
    is_external_item(content)
        || is_bare_pipe(content)
        || left == MathClass::Fence
        || right == MathClass::Fence
}

fn is_number_text(text: &str) -> bool {
    let dots = text.chars().filter(|c| *c == '.').count();
    text.chars().all(|c| c.is_ascii_digit() || c == '.')
        && dots != text.len()
        && dots <= 1
}

fn is_external_item(content: &Content) -> bool {
    match content.source_body() {
        Content::Styled(styled) => is_external_item(&styled.body),
        Content::ShowRecipe(recipe) => is_external_item(&recipe.body),
        Content::Located(located) => is_external_item(&located.body),
        Content::Realized(realized) => is_external_item(&realized.visual),
        // Text broken into lines is a block of rows, not a spaced word.
        Content::Text(text) => {
            !is_number_text(text) && !text.contains(super::grid_composition::is_newline)
        }
        Content::Sequence(children) => children.iter().any(is_external_item),
        Content::HtmlElem(_)
        | Content::HtmlFrame(_)
        | Content::Par { .. }
        | Content::Heading(_)
        | Content::Title(_)
        | Content::Strong(_)
        | Content::Emph(_)
        | Content::Raw(_)
        | Content::ListItem(_)
        | Content::EnumItem(_)
        | Content::Link(_)
        | Content::Ref(_)
        | Content::CounterDisplay(_)
        | Content::Outline(_)
        | Content::OutlineEntry(_)
        | Content::Figure(_)
        | Content::FigureCaption(_)
        | Content::Image(_)
        | Content::Shape(_)
        | Content::Curve(_)
        | Content::Transform(_)
        | Content::Grid(_)
        | Content::GridHeader(_)
        | Content::GridFooter(_)
        | Content::GridCell(_)
        | Content::SetPage(_)
        | Content::PageRun(_)
        | Content::Align(_)
        | Content::Place(_)
        | Content::Flush(_)
        | Content::Divider(_)
        | Content::Terms(_)
        | Content::TermItem(_)
        | Content::Quote(_)
        | Content::Document { .. }
        | Content::Asset { .. }
        | Content::SmartQuote(_)
        | Content::PdfAttach(_)
        | Content::PdfArtifact(_)
        | Content::Underline(_)
        | Content::Strike(_)
        | Content::Overline(_)
        | Content::SmallCaps { .. }
        | Content::Pad(_)
        | Content::Hide(_)
        | Content::VSpace(_)
        | Content::Pagebreak(_)
        | Content::Colbreak(_)
        | Content::Stack(_)
        | Content::Boxed(_)
        | Content::Block(_)
        | Content::TableCell(_)
        | Content::Bibliography(_)
        | Content::Cite(_)
        | Content::Footnote(_)
        | Content::FootnoteEntry(_)
        | Content::TableHeader(_)
        | Content::TableFooter(_)
        | Content::GridHLine(_)
        | Content::GridVLine(_)
        | Content::TableHLine(_)
        | Content::TableVLine(_)
        | Content::Table(_)
        | Content::Repeat(_)
        | Content::Columns(_)
        | Content::State(_)
        | Content::StateDisplay(_)
        | Content::CounterDisplayCallback(_)
        | Content::ContextBlock(_)
        | Content::Dynamic(_) => true,
        Content::MathText(_)
        | Content::Symbol(_)
        | Content::MathIdent(_)
        | Content::Source(_)
        | Content::Equation(_)
        | Content::MathSequence(_)
        | Content::MathFrac(_)
        | Content::MathAttach(_)
        | Content::MathPrimes(_)
        | Content::MathRoot(_)
        | Content::MathStretch(_)
        | Content::MathDelimited(_)
        | Content::MathLr(_)
        | Content::MathMid(_)
        | Content::MathOverbrace(_)
        | Content::MathUnderbrace(_)
        | Content::MathUnderbracket(_)
        | Content::MathUnderparen(_)
        | Content::MathUndershell(_)
        | Content::MathOverbracket(_)
        | Content::MathOverparen(_)
        | Content::MathOvershell(_)
        | Content::MathAlignPoint(_)
        | Content::Linebreak(_)
        | Content::MathMatrix(_)
        | Content::MathCases(_)
        | Content::MathAccent(_)
        | Content::MathCancel(_)
        | Content::MathUnderline(_)
        | Content::MathOverline(_)
        | Content::MathVec(_)
        | Content::MathClassOverride(_)
        | Content::MathLimitsOverride(_)
        | Content::MathUnderover(_)
        | Content::MathOp(_)
        | Content::MathStyled(_)
        | Content::Label(_)
        | Content::CounterUpdate(_)
        | Content::HSpace(_)
        | Content::Metadata(_)
        | Content::StateUpdate(_)
        | Content::Empty
        | Content::Space
        | Content::SpaceFromNewline
        | Content::Parbreak => false,
    }
}

fn is_bare_pipe(content: &Content) -> bool {
    match content.source_body() {
        Content::MathText(text) | Content::Symbol(text) | Content::MathIdent(text) => {
            text.as_str() == "|"
        }
        Content::MathStyled(e) => is_bare_pipe(&e.body),
        Content::Styled(styled) => is_bare_pipe(&styled.body),
        Content::Source(_)
        | Content::ShowRecipe(_)
        | Content::Realized(_)
        | Content::Located(_)
        | Content::Empty
        | Content::Text(_)
        | Content::Space
        | Content::SpaceFromNewline
        | Content::Parbreak
        | Content::Sequence(_)
        | Content::HtmlElem(_)
        | Content::HtmlFrame(_)
        | Content::Par { .. }
        | Content::Heading(_)
        | Content::Title(_)
        | Content::Strong(_)
        | Content::Emph(_)
        | Content::Raw(_)
        | Content::ListItem(_)
        | Content::EnumItem(_)
        | Content::Link(_)
        | Content::Equation(_)
        | Content::MathSequence(_)
        | Content::MathFrac(_)
        | Content::MathAttach(_)
        | Content::MathPrimes(_)
        | Content::MathRoot(_)
        | Content::MathStretch(_)
        | Content::MathDelimited(_)
        | Content::MathLr(_)
        | Content::MathMid(_)
        | Content::MathOverbrace(_)
        | Content::MathUnderbrace(_)
        | Content::MathUnderbracket(_)
        | Content::MathUnderparen(_)
        | Content::MathUndershell(_)
        | Content::MathOverbracket(_)
        | Content::MathOverparen(_)
        | Content::MathOvershell(_)
        | Content::MathAlignPoint(_)
        | Content::Linebreak(_)
        | Content::MathMatrix(_)
        | Content::MathCases(_)
        | Content::MathAccent(_)
        | Content::MathCancel(_)
        | Content::MathUnderline(_)
        | Content::MathOverline(_)
        | Content::MathVec(_)
        | Content::MathClassOverride(_)
        | Content::MathLimitsOverride(_)
        | Content::MathUnderover(_)
        | Content::MathOp(_)
        | Content::Label(_)
        | Content::Ref(_)
        | Content::CounterDisplay(_)
        | Content::CounterUpdate(_)
        | Content::Outline(_)
        | Content::OutlineEntry(_)
        | Content::Figure(_)
        | Content::FigureCaption(_)
        | Content::Image(_)
        | Content::Shape(_)
        | Content::Curve(_)
        | Content::Transform(_)
        | Content::Grid(_)
        | Content::GridHeader(_)
        | Content::GridFooter(_)
        | Content::GridCell(_)
        | Content::SetPage(_)
        | Content::PageRun(_)
        | Content::Align(_)
        | Content::Place(_)
        | Content::Flush(_)
        | Content::Divider(_)
        | Content::Terms(_)
        | Content::TermItem(_)
        | Content::Quote(_)
        | Content::Document { .. }
        | Content::Asset { .. }
        | Content::SmartQuote(_)
        | Content::PdfAttach(_)
        | Content::PdfArtifact(_)
        | Content::Underline(_)
        | Content::Strike(_)
        | Content::Overline(_)
        | Content::SmallCaps { .. }
        | Content::Pad(_)
        | Content::Hide(_)
        | Content::HSpace(_)
        | Content::VSpace(_)
        | Content::Pagebreak(_)
        | Content::Colbreak(_)
        | Content::Stack(_)
        | Content::Boxed(_)
        | Content::Block(_)
        | Content::TableCell(_)
        | Content::Bibliography(_)
        | Content::Cite(_)
        | Content::Footnote(_)
        | Content::FootnoteEntry(_)
        | Content::TableHeader(_)
        | Content::TableFooter(_)
        | Content::GridHLine(_)
        | Content::GridVLine(_)
        | Content::TableHLine(_)
        | Content::TableVLine(_)
        | Content::Table(_)
        | Content::Repeat(_)
        | Content::Columns(_)
        | Content::Metadata(_)
        | Content::State(_)
        | Content::StateUpdate(_)
        | Content::StateDisplay(_)
        | Content::CounterDisplayCallback(_)
        | Content::ContextBlock(_)
        | Content::Dynamic(_) => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entities::elements::math_attach::MathAttachSlot;

    #[test]
    fn p1132h_nabla_usa_classe_do_glifo_resolvido() {
        let nabla = Content::MathIdent("nabla".into());
        let times = Content::MathText("×".into());
        let b = Content::MathIdent("B".into());
        assert_eq!(base_math_class(&nabla), MathClass::Unary);
        assert_eq!(default_math_class('⋅'), Some(MathClass::Binary));
        assert_eq!(
            compute_gaps(&[nabla, times, b], 11.0, false, 3.652),
            vec![MEDIUM * 11.0, MEDIUM * 11.0],
        );
    }

    #[test]
    fn p1132i_modulo_pareado_nao_recebe_espaco_interno() {
        let pipe = || Content::MathText("|".into());
        let x = Content::MathIdent("x".into());
        assert_eq!(
            compute_gaps(&[pipe(), x, pipe()], 11.0, false, 3.652),
            vec![0.0, 0.0]
        );
    }

    #[test]
    fn p1132u_modulo_pareado_conserva_espaco_externo() {
        let two = Content::MathText("2".into());
        let pipe = || Content::MathText("|".into());
        let e = Content::MathIdent("E".into());
        assert_eq!(
            compute_gaps(&[two, Content::Space, pipe(), e, pipe()], 11.0, false, 3.652),
            vec![3.652, 0.0, 0.0],
        );
    }

    #[test]
    fn p1132u_modulo_pareado_suprime_espaco_externo_em_script() {
        let pipe = || Content::MathText("|".into());
        let z = Content::MathIdent("z".into());
        let eq = Content::MathText("=".into());
        assert_eq!(
            compute_gaps(&[pipe(), z, pipe(), eq], 7.7, true, 2.5564),
            vec![0.0, 0.0, 0.0],
        );
    }

    #[test]
    fn p1132i_pipe_solitario_conserva_espaco_de_separador() {
        let x = Content::MathIdent("x".into());
        let pipe = Content::MathText("|".into());
        let y = Content::MathIdent("y".into());
        assert_eq!(
            compute_gaps(
                &[x, Content::Space, pipe, Content::Space, y],
                11.0,
                false,
                3.652
            ),
            vec![3.652, 3.652]
        );
    }

    #[test]
    fn p1132s_texto_spaced_conserva_espaco_real_em_script() {
        let p = Content::MathIdent("p".into());
        let prime = Content::Text("prime".into());
        assert_eq!(
            compute_gaps(&[p, Content::Space, prime], 7.7, true, 2.5564),
            vec![2.5564],
        );
    }

    #[test]
    fn p1132s_binario_continua_sem_espaco_em_script() {
        let a = Content::MathIdent("a".into());
        let plus = Content::MathText("+".into());
        let b = Content::MathIdent("b".into());
        assert_eq!(compute_gaps(&[a, plus, b], 7.7, true, 2.5564), vec![0.0, 0.0],);
    }

    #[test]
    fn p1132s_hspace_preserva_alinhamento_das_fronteiras() {
        let f = Content::MathIdent("f".into());
        let thin =
            Content::h_space(crate::entities::layout_types::Length::em(1.0 / 6.0), true);
        let d =
            Content::math_class_override(MathClass::Unary, Content::MathText("d".into()));
        let z = Content::MathIdent("z".into());
        let eq = Content::MathText("=".into());
        let two = Content::MathText("2".into());
        assert_eq!(
            compute_gaps(&[f, thin, d, z, eq, two], 11.0, false, 3.652),
            vec![0.0, 0.0, 0.0, THICK * 11.0, THICK * 11.0],
        );
    }

    #[test]
    fn p1132t_sequencia_textual_atomica_conserva_spaced_externo() {
        let bra = Content::sequence(vec![
            Content::Text("⟨".into()),
            Content::MathIdent("phi".into()),
            Content::Text("|".into()),
        ]);
        assert_eq!(
            compute_gaps(
                &[bra.clone(), Content::Space, Content::Empty],
                11.0,
                false,
                3.652
            ),
            vec![3.652],
        );
        assert_eq!(
            compute_gaps(&[Content::Empty, Content::Space, bra], 11.0, false, 3.652),
            vec![3.652],
        );
    }

    fn ident(s: &str) -> Content {
        Content::MathIdent(s.into())
    }
    fn text(s: &str) -> Content {
        Content::MathText(s.into())
    }

    // ── node_math_class ──────────────────────────────────────────────

    #[test]
    fn ident_letra_e_alphabetic() {
        assert_eq!(
            node_math_class(&ident("a")),
            (MathClass::Alphabetic, MathClass::Alphabetic)
        );
    }

    #[test]
    fn text_igual_e_relation() {
        assert_eq!(
            node_math_class(&text("=")),
            (MathClass::Relation, MathClass::Relation)
        );
    }

    #[test]
    fn text_mais_e_vary() {
        assert_eq!(node_math_class(&text("+")), (MathClass::Vary, MathClass::Vary));
    }

    #[test]
    fn text_virgula_e_punctuation() {
        assert_eq!(
            node_math_class(&text(",")),
            (MathClass::Punctuation, MathClass::Punctuation)
        );
    }

    #[test]
    fn class_override_forca_classe() {
        let c = Content::math_class_override(MathClass::Relation, text("♥"));
        assert_eq!(node_math_class(&c), (MathClass::Relation, MathClass::Relation));
    }

    #[test]
    fn frac_default_normal() {
        let c = Content::math_frac(ident("a"), ident("b"));
        assert_eq!(node_math_class(&c), (MathClass::Normal, MathClass::Normal));
    }

    #[test]
    fn p1135_matrix_expoe_classes_dos_delimitadores() {
        let rows = vec![vec![ident("a")]];
        let fenced = Content::math_matrix(rows.clone(), ('(', ')'));
        assert_eq!(node_math_class(&fenced), (MathClass::Opening, MathClass::Closing));
        let det = Content::math_op(Content::Text("det".into()), false);
        assert_eq!(compute_gaps(&[det, fenced], 11.0, false, 3.652), vec![0.0]);

        let bare = Content::math_matrix(rows, ('\0', '\0'));
        assert_eq!(node_math_class(&bare), (MathClass::Normal, MathClass::Normal));
    }

    // ── promote_vary ─────────────────────────────────────────────────

    #[test]
    fn vary_promovido_apos_alphabetic() {
        assert_eq!(
            promote_vary(MathClass::Vary, Some(MathClass::Alphabetic)),
            MathClass::Binary
        );
    }

    #[test]
    fn vary_promovido_apos_closing() {
        assert_eq!(
            promote_vary(MathClass::Vary, Some(MathClass::Closing)),
            MathClass::Binary
        );
    }

    #[test]
    fn vary_nao_promovido_no_inicio() {
        assert_eq!(promote_vary(MathClass::Vary, None), MathClass::Vary);
    }

    #[test]
    fn vary_nao_promovido_apos_relation() {
        assert_eq!(
            promote_vary(MathClass::Vary, Some(MathClass::Relation)),
            MathClass::Vary
        );
    }

    #[test]
    fn classe_nao_vary_e_ignorada() {
        assert_eq!(
            promote_vary(MathClass::Relation, Some(MathClass::Alphabetic)),
            MathClass::Relation
        );
    }

    // ── spacing_between ──────────────────────────────────────────────

    #[test]
    fn relation_e_thick() {
        assert_eq!(
            spacing_between(MathClass::Relation, MathClass::Alphabetic, 10.0),
            THICK * 10.0
        );
    }

    #[test]
    fn binary_e_medium() {
        assert_eq!(
            spacing_between(MathClass::Alphabetic, MathClass::Binary, 10.0),
            MEDIUM * 10.0
        );
    }

    #[test]
    fn opening_e_zero() {
        assert_eq!(spacing_between(MathClass::Opening, MathClass::Alphabetic, 10.0), 0.0);
    }

    #[test]
    fn closing_e_zero() {
        assert_eq!(spacing_between(MathClass::Alphabetic, MathClass::Closing, 10.0), 0.0);
    }

    #[test]
    fn duas_relacoes_seguidas_e_zero() {
        assert_eq!(spacing_between(MathClass::Relation, MathClass::Relation, 10.0), 0.0);
    }

    #[test]
    fn punctuation_thin_a_seguir() {
        assert_eq!(
            spacing_between(MathClass::Punctuation, MathClass::Alphabetic, 10.0),
            THIN * 10.0
        );
    }

    #[test]
    fn antes_de_punctuation_e_zero() {
        assert_eq!(
            spacing_between(MathClass::Alphabetic, MathClass::Punctuation, 10.0),
            0.0
        );
    }

    #[test]
    fn normal_normal_e_zero() {
        assert_eq!(spacing_between(MathClass::Normal, MathClass::Normal, 10.0), 0.0);
    }

    #[test]
    fn relation_domina_thick_maior_que_medium() {
        for (size, scale) in [(18.0, 1.0), (36.0, 2.0)] {
            for (class, expected) in [
                (MathClass::Relation, 5.0),
                (MathClass::Binary, 4.0),
                (MathClass::Large, 3.0),
            ] {
                let actual = spacing_between(class, MathClass::Alphabetic, size);
                assert!((actual - expected * scale).abs() < 1e-9);
            }
        }
    }

    // ── compute_gaps ─────────────────────────────────────────────────

    #[test]
    fn a_igual_b_produz_thick_dos_dois_lados() {
        let nodes = vec![ident("a"), text("="), ident("b")];
        let gaps = compute_gaps(&nodes, 10.0, false, 0.0);
        assert_eq!(gaps, vec![THICK * 10.0, THICK * 10.0]);
    }

    #[test]
    fn a_mais_b_promove_vary_e_produz_medium() {
        let nodes = vec![ident("a"), text("+"), ident("b")];
        let gaps = compute_gaps(&nodes, 10.0, false, 0.0);
        assert_eq!(gaps, vec![MEDIUM * 10.0, MEDIUM * 10.0]);
    }

    #[test]
    fn mais_no_inicio_nao_promove_fica_zero() {
        // `+b` (unário): sem item anterior, Vary não promove → sem regra
        // aplicável → 0.
        let nodes = vec![text("+"), ident("b")];
        let gaps = compute_gaps(&nodes, 10.0, false, 0.0);
        assert_eq!(gaps, vec![0.0]);
    }

    #[test]
    fn abre_e_fecha_parenteses_produz_zero() {
        let c = Content::math_delimited('(', ident("a"), ')');
        let nodes = vec![c];
        let gaps = compute_gaps(&nodes, 10.0, false, 0.0);
        assert!(gaps.is_empty());
    }

    #[test]
    fn no_unico_nao_produz_gaps() {
        let nodes = vec![ident("a")];
        assert!(compute_gaps(&nodes, 10.0, false, 0.0).is_empty());
    }

    #[test]
    fn zero_nos_nao_produz_gaps() {
        let nodes: Vec<Content> = vec![];
        assert!(compute_gaps(&nodes, 10.0, false, 0.0).is_empty());
    }

    // ── P903: texto literal entre aspas recebe espaço dos dois lados ──
    //
    // Achado catalogado em P897 (secção "fora de escopo"), confirmado
    // isoladamente aqui: `$ a "texto" b $` não tinha espaço nenhum à volta
    // de "texto" — `Content::Text` caía em `MathClass::Normal` via `_` de
    // `base_math_class`, e o par (Alphabetic, Normal) não tem regra
    // explícita em `spacing_between_class`, caindo no catch-all `None`
    // (0.0 antes de P903). Paridade vanilla: `TextItem::create` marca o
    // item como "spaced" — `process.rs::spacing()` usa isso como fallback
    // de última prioridade quando nenhuma regra de classe (Punctuation/
    // Opening/Closing/Relation/Binary/Large) se aplica.

    fn literal_text(s: &str) -> Content {
        Content::Text(s.into())
    }

    #[test]
    fn texto_literal_entre_identificadores_recebe_espaco_dos_dois_lados() {
        let nodes = vec![
            ident("a"),
            Content::Space,
            literal_text("texto"),
            Content::Space,
            ident("b"),
        ];
        let gaps = compute_gaps(&nodes, 10.0, false, 4.2);
        assert_eq!(
            gaps,
            vec![4.2, 4.2],
            "texto literal deve ter text_space_pt dos dois lados, não 0.0"
        );
    }

    #[test]
    fn texto_literal_sozinho_nao_produz_gaps() {
        let nodes = vec![literal_text("texto")];
        assert!(compute_gaps(&nodes, 10.0, false, 4.2).is_empty());
    }

    #[test]
    fn texto_literal_e_alphabetic() {
        assert_eq!(
            node_math_class(&literal_text("texto")),
            (MathClass::Alphabetic, MathClass::Alphabetic)
        );
    }

    #[test]
    fn texto_literal_antes_de_virgula_continua_sem_espaco() {
        // Regra explícita de Punctuation (0.0, "quer" zero) continua a
        // ganhar sobre o fallback de item espaçado — mesma prioridade do
        // vanilla (o match de `spacing()` resolve as regras de classe
        // ANTES de sequer consultar `is_spaced()`).
        let nodes = vec![literal_text("texto"), text(",")];
        let gaps = compute_gaps(&nodes, 10.0, false, 4.2);
        assert_eq!(
            gaps,
            vec![0.0],
            "vírgula continua sem espaço antes, mesmo após texto literal"
        );
    }

    // ── P907 Parte A: `|` como fence recebe espaço dos dois lados ────
    //
    // Achado registado em P825 (`spacing.md` "fora de escopo"), reconfirmado
    // ainda presente em P903. Paridade vanilla (`math/ir/item.rs::
    // MathItem::is_spaced`): `class() == Fence` é SEMPRE "spaced",
    // incondicionalmente — mecanismo idêntico ao já usado para
    // `Content::Text` (P903), só o gatilho muda (classe, não tipo de nó).
    // `|` como fence recebe `unicode_math_class::class('|') ==
    // Some(MathClass::Fence)` via `default_math_class` (delegação TR25,
    // já correcto — não é isto que falta).

    #[test]
    fn fence_entre_identificadores_recebe_espaco_da_fonte() {
        let nodes = vec![
            Content::math_class_override(MathClass::Fence, text("|")),
            Content::Space,
            ident("x"),
        ];
        let gaps = compute_gaps(&nodes, 10.0, false, 4.2);
        assert_eq!(gaps, vec![4.2], "fence deve receber text_space_pt");
    }

    #[test]
    fn fence_dos_dois_lados_recebe_espaco_da_fonte() {
        let nodes = vec![
            ident("RR"),
            Content::Space,
            Content::math_class_override(MathClass::Fence, text("|")),
            Content::Space,
            ident("x"),
        ];
        let gaps = compute_gaps(&nodes, 10.0, false, 4.2);
        assert_eq!(
            gaps,
            vec![4.2, 4.2],
            "fence deve receber text_space_pt dos dois lados"
        );
    }

    #[test]
    fn fence_antes_de_punctuation_continua_sem_espaco() {
        // Regra explícita de Punctuation continua a ganhar sobre o fallback
        // de item espaçado — mesma prioridade já confirmada para texto
        // literal (`texto_literal_antes_de_virgula_continua_sem_espaco`).
        let nodes =
            vec![Content::math_class_override(MathClass::Fence, text("|")), text(",")];
        let gaps = compute_gaps(&nodes, 10.0, false, 4.2);
        assert_eq!(
            gaps,
            vec![0.0],
            "vírgula continua sem espaço antes, mesmo após fence"
        );
    }

    #[test]
    fn modulo_delimitado_expoe_fence_nas_faces_externas() {
        // P1132u: `|x|` é compacto internamente, mas as faces externas do
        // delimitado são Fence e recebem o espaço real da fonte.
        let c = Content::math_delimited('|', ident("x"), '|');
        let nodes = vec![ident("a"), Content::Space, c, Content::Space, ident("b")];
        let gaps = compute_gaps(&nodes, 10.0, false, 4.2);
        assert_eq!(
            gaps,
            vec![4.2, 4.2],
            "as faces externas de |x| devem preservar o espaço de Fence"
        );
    }

    // ── P907 Parte B: operadores com nome (`min`/`max`/`lim`/...) ────
    //
    // Achado registado em P903 (`spacing.md` "fora de escopo"): `min f(x)`
    // sem espaço no cristalino (`min𝑓(𝑥)`), vanilla mostra `min 𝑓(𝑥)`.
    // Causa confirmada por leitura do vanilla real (`math/ir/resolve.rs::
    // resolve_op`, não inferida): `Content::MathOp` (`min`/`max`/`lim`/
    // `sin`/etc., via `make_math_module`) corresponde a `OpElem` no
    // vanilla, que recebe SEMPRE `MathClass::Large` — independente da
    // flag `limits`. `base_math_class` do cristalino não tinha nenhum
    // braço para `Content::MathOp`, caindo no catch-all `Normal` — por
    // isso a regra "(Large, _) => THIN" nunca disparava.
    //
    // Segunda causa, só visível no caso COM subscrito (`min_(x)`):
    // `ScriptsItem::create` do vanilla (`math/ir/item.rs`) tem a doc
    // explícita "The resulting item inherits its math class from the
    // base" — `min_(x)` (MathAttach) herda `Large` de `min`, não cai em
    // Normal. `base_math_class` do cristalino não tinha braço para
    // `Content::MathAttach` (mesmo catch-all `Normal`) — por isso o caso
    // COM subscrito continuaria sem espaço mesmo depois de corrigir só o
    // `MathOp`.

    #[test]
    fn math_op_e_large() {
        let op = Content::math_op(Content::text("min"), true);
        assert_eq!(node_math_class(&op), (MathClass::Large, MathClass::Large));
    }

    #[test]
    fn math_op_sem_limits_tambem_e_large() {
        // `resolve_op` do vanilla ignora a flag `limits` para a classe —
        // `sin`/`cos`/etc (limits=false) são Large tal como `min`/`max`.
        let op = Content::math_op(Content::text("sin"), false);
        assert_eq!(node_math_class(&op), (MathClass::Large, MathClass::Large));
    }

    #[test]
    fn min_seguido_de_alphabetic_recebe_thin_sem_subscrito() {
        let nodes = vec![Content::math_op(Content::text("min"), true), ident("f")];
        let gaps = compute_gaps(&nodes, 18.0, false, 0.0);
        assert_eq!(
            gaps,
            vec![THIN * 18.0],
            "min sem subscrito deve ter THIN antes do conteúdo seguinte"
        );
    }

    #[test]
    fn min_com_subscrito_recebe_thin_antes_do_conteudo_seguinte() {
        // MathAttach(min, sub: x) deve herdar Large de `min` (paridade
        // `ScriptsItem::create` vanilla), não cair em Normal.
        let min_attach = Content::math_attach_scripts(
            Content::math_op(Content::text("min"), true),
            MathAttachSlot::Omitted,
            MathAttachSlot::Omitted,
            MathAttachSlot::Present(ident("x")),
            MathAttachSlot::Omitted,
        );
        let nodes = vec![min_attach, ident("f")];
        let gaps = compute_gaps(&nodes, 18.0, false, 0.0);
        assert_eq!(
            gaps,
            vec![THIN * 18.0],
            "min_(x) deve ter THIN antes do conteúdo seguinte"
        );
    }

    #[test]
    fn min_antes_de_parenteses_continua_sem_espaco() {
        // (Large, Opening) => 0 — regra explícita já existente, não deve
        // regredir: `min(x)`-estilo (delimitador logo a seguir) continua
        // sem espaço extra.
        let c = Content::math_delimited('(', ident("x"), ')');
        let nodes = vec![Content::math_op(Content::text("min"), true), c];
        let gaps = compute_gaps(&nodes, 18.0, false, 0.0);
        assert_eq!(gaps, vec![0.0], "min antes de delimitador continua sem espaço extra");
    }

    // ── P891: in_script suprime todas as regras ──────────────────────

    #[test]
    fn p891_in_script_suprime_thick_de_relation() {
        // `i=0` dentro de script: sem in_script, `=` (Relation) produziria
        // THICK dos dois lados (par Alphabetic/Relation e Relation/Normal,
        // paridade `a_igual_b_produz_thick_dos_dois_lados`). Em script size,
        // vanilla suprime por completo (`process.rs::spacing`, condição
        // "unless in script size").
        let nodes = vec![ident("i"), text("="), text("0")];
        let gaps = compute_gaps(&nodes, 10.0, true, 0.0);
        assert_eq!(gaps, vec![0.0, 0.0]);
    }

    #[test]
    fn p891_in_script_suprime_medium_de_binary() {
        let nodes = vec![ident("a"), text("+"), ident("b")];
        let gaps = compute_gaps(&nodes, 10.0, true, 0.0);
        assert_eq!(gaps, vec![0.0, 0.0]);
    }

    #[test]
    fn p891_fora_de_script_continua_normal() {
        // Confirma que a mudança não afecta o comportamento pré-existente
        // quando in_script é false (regressão contra o caso base já testado).
        let nodes = vec![ident("a"), text("="), ident("b")];
        let gaps = compute_gaps(&nodes, 10.0, false, 0.0);
        assert_eq!(gaps, vec![THICK * 10.0, THICK * 10.0]);
    }

    // ── P1043: Pares de independência testcase() para spacing.rs:308 ─────────

    #[test]
    fn p1043_math_spacing_prev_spaced_only_isolada() {
        // C1=T, C2=F: prev_is_spaced && !is_spaced -> gap = text_space_pt
        let nodes = vec![Content::Text("a".into()), Content::Space, Content::Empty];
        let gaps = compute_gaps(&nodes, 10.0, false, 3.5);
        assert_eq!(gaps, vec![3.5]);
    }

    #[test]
    fn p1043_math_spacing_curr_spaced_only_isolada() {
        // C1=F, C2=T: !prev_is_spaced && is_spaced -> gap = text_space_pt
        let nodes = vec![Content::Empty, Content::Space, Content::Text("b".into())];
        let gaps = compute_gaps(&nodes, 10.0, false, 3.5);
        assert_eq!(gaps, vec![3.5]);
    }

    #[test]
    fn p1043_math_spacing_neither_spaced_isolada() {
        // C1=F, C2=F: !prev_is_spaced && !is_spaced -> gap = 0.0
        let nodes = vec![Content::Empty, Content::Empty];
        let gaps = compute_gaps(&nodes, 10.0, false, 3.5);
        assert_eq!(gaps, vec![0.0]);
    }
    #[test]
    fn p1494_newline_space_tem_classe_matematica_neutra() {
        assert_eq!(base_math_class(&Content::Space), MathClass::Normal);
        assert_eq!(base_math_class(&Content::SpaceFromNewline), MathClass::Normal);
    }

    #[test]
    fn spaced_items_take_a_gap_only_from_a_source_space() {
        let glued = vec![ident("a"), literal_text("xy"), ident("b")];
        assert_eq!(compute_gaps(&glued, 10.0, false, 4.2), vec![0.0, 0.0]);
        let spaced = vec![
            ident("a"),
            Content::Space,
            literal_text("xy"),
            Content::Space,
            ident("b"),
        ];
        assert_eq!(compute_gaps(&spaced, 10.0, false, 4.2), vec![4.2, 4.2]);
        let pipes = vec![ident("x"), text("|"), ident("y"), text("|"), ident("z")];
        assert_eq!(compute_gaps(&pipes, 10.0, false, 4.2), vec![0.0, 0.0, 0.0, 0.0]);
    }

    #[test]
    fn lr_groups_are_spaced_only_when_one_item_remains() {
        let lr = |items: Vec<Content>| {
            Content::math_lr(
                Content::MathSequence(items.into()),
                crate::entities::rel::Rel::from_percent(100.0),
                false,
            )
        };
        let group = lr(vec![ident("a"), text("|")]);
        assert_eq!(node_math_class(&group), (MathClass::Normal, MathClass::Closing));
        assert_eq!(
            compute_gaps(&[group, Content::Space, ident("x")], 10.0, false, 4.2),
            vec![0.0]
        );
        let lone = lr(vec![Content::Symbol("\u{200b}".into()), text("|")]);
        assert_eq!(
            compute_gaps(&[lone, Content::Space, ident("x")], 10.0, false, 4.2),
            vec![4.2]
        );
    }
}

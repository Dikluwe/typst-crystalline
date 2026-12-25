//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/infra/shaper/font_selection.md
//! @prompt-hash a5c592fe
//! @layer L3
//! @updated 2026-10-24

use super::bidi::BidiRun;
use super::cache::{FaceCache, FirstResolution, PrimaryResolution};
use crate::fallback_fonts::{
    fallback_font_list_for, math_fallback_font_list, text_fallback_font_list,
};
use std::collections::HashMap;
use typst_core::contracts::world::World;
use typst_core::entities::font_book::{FontInfo, FontVariant};
use typst_core::entities::font_list::FontList;
use typst_core::entities::layout_types::TextStyle;
use unicode_script::{Script, UnicodeScript};

/// The primary candidates for `style`: only the families of the font list
/// when `no_fallback` is set, else the families and their fallback chains.
pub(super) fn select_primary(
    world: &dyn World,
    font_list: &FontList,
    variant: &FontVariant,
    face_cache: &mut FaceCache,
    style: &TextStyle,
) -> Vec<FontCandidate> {
    if style.no_fallback {
        resolve_candidates(world, font_list, variant, face_cache).unwrap_or_default()
    } else {
        primary_candidates(world, font_list, variant, face_cache, style.math)
    }
}

pub(super) fn primary_candidates(
    world: &dyn World,
    font_list: &FontList,
    variant: &FontVariant,
    face_cache: &mut FaceCache,
    math: bool,
) -> Vec<FontCandidate> {
    if let Some(entry) = face_cache.primary_resolution.as_ref() {
        if entry.font_list == *font_list
            && entry.variant == *variant
            && entry.math == math
        {
            return entry.candidates.clone();
        }
    }
    let mut primary =
        resolve_candidates(world, font_list, variant, face_cache).unwrap_or_default();
    // Language mode selects the fallback chain; a MATH table is only capability.
    if math && !primary.is_empty() {
        for family in math_fallback_font_list() {
            let math_font_list = FontList::single(ecow::EcoString::from(*family));
            if let Some(cands) =
                resolve_candidates(world, &math_font_list, variant, face_cache)
            {
                for cand in cands {
                    if !primary.iter().any(|p| p.slot_idx == cand.slot_idx) {
                        primary.push(cand);
                    }
                }
            }
        }
    }

    // Cadeia textual declarativa do vanilla: famílias escolhidas primeiro,
    // depois fallback comum, só então busca global por cobertura.
    for family in text_fallback_font_list() {
        let list = FontList::single(ecow::EcoString::from(*family));
        if let Some(candidates) = resolve_candidates(world, &list, variant, face_cache) {
            for candidate in candidates {
                if !primary.iter().any(|item| item.slot_idx == candidate.slot_idx) {
                    primary.push(candidate);
                }
            }
        }
    }

    // Class recovery only for worlds without the common chain.
    if primary.is_empty() {
        let first_family = font_list
            .as_slice()
            .first()
            .and_then(|f| f.name.as_str())
            .unwrap_or("");
        let fallback_list = fallback_font_list_for(first_family);
        for family in fallback_list {
            let fallback_font_list = FontList::single(ecow::EcoString::from(*family));
            if let Some(cands) =
                resolve_candidates(world, &fallback_font_list, variant, face_cache)
            {
                if !cands.is_empty() {
                    primary = cands;
                    break;
                }
            }
        }
    }

    // A failed face makes completeness unproved; keep catalog queries on misses.
    if !primary.is_empty() && face_cache.map.values().all(Option::is_some) {
        face_cache.primary_resolution = Some(PrimaryResolution {
            font_list: font_list.clone(),
            variant: *variant,
            math,
            candidates: primary.clone(),
        });
    }
    primary
}

/// Resolve only the first readable face; its bounded cache never represents a full chain.
pub(super) fn first_candidate(
    world: &dyn World,
    font_list: &FontList,
    variant: &FontVariant,
    face_cache: &mut FaceCache,
) -> Option<FontCandidate> {
    if let Some(entry) = face_cache.primary_resolution.as_ref() {
        if entry.font_list == *font_list && entry.variant == *variant && !entry.math {
            return entry.candidates.first().copied();
        }
    }
    if let Some(entry) = face_cache.first_resolution.as_ref() {
        if entry.font_list == *font_list && entry.variant == *variant {
            return Some(entry.candidate);
        }
    }
    let candidate = (|| {
        let mut acquire = |pattern: &typst_core::entities::font_list::FontNamePattern| {
            let slot_idx = world.select_font(pattern, variant)?;
            let face = face_cache.get(world, slot_idx)?;
            Some(FontCandidate {
                slot_idx,
                units_per_em: face.face().units_per_em().max(1),
            })
        };
        for family in font_list.as_slice() {
            if let Some(candidate) = acquire(&family.name) {
                return Some(candidate);
            }
        }
        let first = font_list
            .as_slice()
            .first()
            .and_then(|f| f.name.as_str())
            .unwrap_or("");
        for family in
            text_fallback_font_list().iter().chain(fallback_font_list_for(first))
        {
            if let Some(candidate) =
                acquire(&typst_core::entities::font_list::FontNamePattern::Literal(
                    (*family).into(),
                ))
            {
                return Some(candidate);
            }
        }
        None
    })();
    if face_cache.map.values().all(Option::is_some) {
        if let Some(candidate) = candidate {
            face_cache.first_resolution = Some(FirstResolution {
                font_list: font_list.clone(),
                variant: *variant,
                candidate,
            });
        }
    }
    candidate
}

/// Candidata a fonte para shaping/fallback.
#[derive(Clone, Copy)]
pub(super) struct FontCandidate {
    pub(super) slot_idx: usize,
    pub(super) units_per_em: u16,
}

/// Resolve as fontes declaradas na `FontList` (primárias), na ordem do
/// utilizador. Se nenhuma resolver, `try_shape` cai no fallback `Text`.
pub(super) fn resolve_candidates(
    world: &dyn World,
    font_list: &FontList,
    variant: &FontVariant,
    face_cache: &mut FaceCache,
) -> Option<Vec<FontCandidate>> {
    let mut candidates = Vec::new();
    for family in font_list.as_slice() {
        if let Some(idx) = world.select_font(&family.name, variant) {
            if let Some(cached) = face_cache.get(world, idx) {
                let units_per_em = cached.face().units_per_em().max(1);
                candidates.push(FontCandidate { slot_idx: idx, units_per_em });
            }
        }
    }
    if candidates.is_empty() {
        None
    } else {
        Some(candidates)
    }
}

/// Conjunto de candidatas primárias + fallback lazy sobre todo o `FontBook`.
///
/// P534: quando as famílias declaradas não cobrem um caractere, procura-se no
/// resto do catálogo na ordem de descoberta. O fallback é lazy para evitar
/// carregar todas as fontes do sistema em documentos que não precisam.
pub(super) struct CandidateSet<'a> {
    world: &'a dyn World,
    face_cache: &'a mut FaceCache,
    primary: Vec<FontCandidate>,
    /// Índices de slot das fontes de fallback. Mantidos como `usize` (não
    /// `FontCandidate`) para evitar carregar/parsear faces apenas durante a
    /// filtragem de candidatos — protótipo P932.
    fallback: Vec<Option<usize>>,
    /// Cache local dos resultados de `World::candidates_for_char` por
    /// caractere. Evita re-allocar o mesmo `Vec<usize>` enquanto se estende
    /// um run de fallback (protótipo P932, variante lazy).
    candidates_cache: HashMap<char, Vec<usize>>,
    /// **P838** — `FontInfo` da primeira primária (o `like` / `ctx.first()`
    /// do vanilla) e a variante activa, para o scoring de similaridade do
    /// fallback global (`FontBook::select_fallback`).
    like: Option<FontInfo>,
    variant: FontVariant,
    /// Whether a character the primaries do not cover may come from any
    /// other font of the book.
    global: bool,
}

impl<'a> CandidateSet<'a> {
    pub(super) fn new(
        world: &'a dyn World,
        primary: Vec<FontCandidate>,
        face_cache: &'a mut FaceCache,
        like: Option<FontInfo>,
        variant: FontVariant,
    ) -> Self {
        Self {
            world,
            face_cache,
            primary,
            fallback: Vec::new(),
            candidates_cache: HashMap::new(),
            like,
            variant,
            global: true,
        }
    }

    /// Keeps every character with the primaries (`text.fallback: false`).
    pub(super) fn with_global_fallback(mut self, global: bool) -> Self {
        self.global = global;
        self
    }

    /// Todos os candidatos que cobrem `c`, em ordem de prioridade (primárias
    /// primeiro, depois fallback lazy na ordem do FontBook).
    /// **P875** — o fallback global é filtrado pelo bitmap `Coverage` do
    /// `FontInfo` antes de carregar a face; só se abrem faces cujo bloco de
    /// 256 codepoints cobre `c`.
    pub(super) fn covering_all(&mut self, c: char) -> Vec<usize> {
        let mut result = Vec::new();
        for (i, cand) in self.primary.iter().enumerate() {
            if face_covers_char(self.world, self.face_cache, cand.slot_idx, c) {
                result.push(i);
            }
        }

        if !self.global {
            return result;
        }
        // P880 — iterar só os candidatos cujo bitmap cobre o bloco de `c`.
        // SystemWorld calcula coverage lazy; MockWorlds usam o FontBook via default.
        let candidates = self.world.candidates_for_char(c);
        self.candidates_cache.insert(c, candidates.clone());
        for slot_idx in candidates {
            // Primárias já foram tratadas pelo índice interno.
            if let Some(pos) =
                self.primary.iter().position(|cand| cand.slot_idx == slot_idx)
            {
                result.push(pos);
                continue;
            }

            let fallback = self.load_fallback(slot_idx);
            let fb_idx = intern_fallback_slot(&mut self.fallback, fallback);
            if self.fallback[fb_idx].is_some() {
                // Protótipo P932 — confiamos no filtro de `Coverage` já pago
                // por `World::candidates_for_char`; não reabrimos a face aqui.
                result.push(self.primary.len() + fb_idx);
            }
        }
        result
    }

    /// Escolhe o candidato que cobre o maior trecho contíguo de `text`
    /// começando em `start`. As primárias têm prioridade: só se nenhuma
    /// primária cobrir o primeiro caractere é que se recai no fallback global.
    /// Devolve `(candidate_idx, end_byte)`. Se nenhuma fonte cobrir o primeiro
    /// caractere, devolve `None`.
    pub(super) fn covering_run(
        &mut self,
        text: &str,
        start: usize,
    ) -> Option<(usize, usize)> {
        let first_char = text[start..].chars().next()?;

        // 1. Tentar primárias primeiro.
        let mut primary_candidates = Vec::new();
        for (i, cand) in self.primary.iter().enumerate() {
            if face_covers_char(self.world, self.face_cache, cand.slot_idx, first_char) {
                primary_candidates.push(i);
            }
        }
        if let Some(result) = self.best_covering_run(text, start, &primary_candidates) {
            return Some(result);
        }

        if !self.global {
            return None;
        }

        // 2. Recair no fallback global. **P838** — o vencedor do scoring de
        // similaridade do vanilla (`FontBook::select_fallback`, com
        // `like` = primeira primária) entra na frente da lista: em empate de
        // comprimento de run (caso CJK típico — todas as candidatas cobrem o
        // run inteiro), vence o scoring em vez da ordem de índice do book.
        // O critério primário continua a ser o run mais longo (P543).
        let mut fallback_candidates = self.covering_all(first_char);
        if let Some(best) = self.world.book().select_fallback(
            self.like.as_ref(),
            &self.variant,
            fallback_candidates.iter().filter_map(|&idx| self.candidate_slot(idx)),
        ) {
            if let Some(pos) = fallback_candidates
                .iter()
                .position(|&idx| self.candidate_slot(idx) == Some(best))
            {
                fallback_candidates.swap(0, pos);
            }
        }
        self.best_covering_run(text, start, &fallback_candidates)
    }

    fn candidate_slot(&self, idx: usize) -> Option<usize> {
        if idx < self.primary.len() {
            self.primary.get(idx).map(|candidate| candidate.slot_idx)
        } else {
            self.fallback.get(idx - self.primary.len()).copied().flatten()
        }
    }

    /// Dado um conjunto de índices de candidatos, escolhe o que cobre o maior
    /// trecho contíguo a partir de `start`.
    fn best_covering_run(
        &mut self,
        text: &str,
        start: usize,
        candidates: &[usize],
    ) -> Option<(usize, usize)> {
        if candidates.is_empty() {
            return None;
        }

        let mut best_idx = candidates[0];
        let mut best_end = start;

        for &idx in candidates {
            let mut end = start;
            for c in text[start..].chars() {
                if matches!(c, '\u{fe00}'..='\u{fe0f}' | '\u{e0100}'..='\u{e01ef}') {
                    end += c.len_utf8();
                    continue;
                }
                let covers = if idx < self.primary.len() {
                    face_covers_char(
                        self.world,
                        self.face_cache,
                        self.primary[idx].slot_idx,
                        c,
                    )
                } else {
                    self.fallback
                        .get(idx - self.primary.len())
                        .and_then(|f| *f)
                        .is_some_and(|slot_idx| self.slot_covers_char(slot_idx, c))
                };
                if !covers {
                    break;
                }
                end += c.len_utf8();
            }
            if end > best_end {
                best_end = end;
                best_idx = idx;
            }
        }

        Some((best_idx, best_end))
    }

    fn load_fallback(&mut self, slot_idx: usize) -> Option<usize> {
        // Protótipo P932 — não carrega a face durante a filtragem; só valida
        // que o índice existe no FontBook.
        self.world.font_info(slot_idx).map(|_| slot_idx)
    }

    /// Verifica se `slot_idx` cobre `c` usando o cache de `candidates_for_char`.
    ///
    /// No `SystemWorld`, a primeira consulta de um caractere preenche o cache
    /// lazy de coverage de todas as fontes; as seguintes são apenas scans do
    /// bitmap. No protótipo P932 isto substitui o carregamento de faces para
    /// confirmar cobertura.
    fn slot_covers_char(&mut self, slot_idx: usize, c: char) -> bool {
        let world = self.world;
        self.candidates_cache
            .entry(c)
            .or_insert_with(|| world.candidates_for_char(c))
            .contains(&slot_idx)
    }

    pub(super) fn selected_face(
        &mut self,
        slot_idx: usize,
    ) -> Option<&ttf_parser::Face<'_>> {
        self.face_cache.get(self.world, slot_idx).map(|cached| cached.face())
    }

    pub(super) fn get(&mut self, idx: usize) -> Option<FontCandidate> {
        if idx < self.primary.len() {
            self.primary.get(idx).copied()
        } else {
            let slot_idx =
                self.fallback.get(idx - self.primary.len()).copied().flatten()?;
            let cached = self.face_cache.get(self.world, slot_idx)?;
            Some(FontCandidate {
                slot_idx,
                units_per_em: cached.face().units_per_em().max(1),
            })
        }
    }
}

/// Interna um slot global numa posição local densa. O valor numérico do slot
/// não pode determinar o tamanho do vetor (P1404, controle U+2060).
pub(super) fn intern_fallback_slot(
    fallback: &mut Vec<Option<usize>>,
    slot: Option<usize>,
) -> usize {
    if let Some(position) = fallback.iter().position(|candidate| *candidate == slot) {
        position
    } else {
        fallback.push(slot);
        fallback.len() - 1
    }
}

fn face_covers_char(
    world: &dyn World,
    face_cache: &mut FaceCache,
    slot_idx: usize,
    c: char,
) -> bool {
    let Some(cached) = face_cache.get(world, slot_idx) else { return false };
    cached.face().glyph_index(c).is_some()
}

/// Sub-run dentro de um BidiRun: todos os caracteres partilham o mesmo script
/// efectivo e a mesma fonte candidata.
pub(super) struct SubRun {
    pub(super) text: String,
    pub(super) candidate_idx: usize,
}

/// P534/P543 — divide um BidiRun em sub-runs por (a) mudança de script
/// Unicode e (b) mudança de fonte necessária para cobertura do caractere.
///
/// **P543**: em vez de escolher a primeira fonte que cobre o caractere
/// actual, escolhe-se a fonte que cobre o maior trecho contíguo a partir da
/// posição actual. Isto evita fragmentação excessiva (ex.: "Hello" → "H" +
/// "ello") quando o FontBook começa por fontes especializadas de cobertura
/// parcial.
pub(super) fn split_run_by_font(
    run: &BidiRun,
    candidates: &mut CandidateSet,
) -> Vec<SubRun> {
    let text = run.text.as_str();
    if text.is_empty() {
        return Vec::new();
    }

    let mut result = Vec::new();
    let mut pos = 0usize;
    let mut current_script = text
        .chars()
        .map(|c| c.script())
        .find(|&script| !is_generic_script(script))
        .unwrap_or(Script::Unknown);
    let mut current: Option<SubRun> = None;

    while pos < text.len() {
        let c = text[pos..].chars().next().unwrap();
        // P1404/P1412 — controles de formato não consultam cobertura global.
        // Conservá-los na entrada evita selecionar outra face por cobertura;
        // shaping e export distinguem controles da identidade do glifo visual.
        if is_p1404_format_control(c) {
            if let Some(ref mut cur) = current {
                cur.text.push(c);
            } else {
                current = Some(SubRun { text: c.to_string(), candidate_idx: 0 });
            }
            pos += c.len_utf8();
            continue;
        }
        let script = effective_script(c.script(), current_script);
        let script_changed = pos > 0 && !is_compatible(script, current_script);

        // Próxima fronteira de script dentro do run.
        let script_end = next_script_boundary(text, pos, script);

        // P543 — fonte que cobre o maior trecho contíguo a partir de pos.
        let (candidate_idx, font_end) =
            candidates.covering_run(text, pos).unwrap_or((0, pos + c.len_utf8()));

        let end_byte = font_end.min(script_end);

        if script_changed {
            if let Some(cur) = current.take() {
                result.push(cur);
            }
            current_script = script;
        }

        if let Some(ref mut cur) = current {
            if cur.candidate_idx == candidate_idx {
                // Mesma fonte: estender o sub-run actual.
                cur.text.push_str(&text[pos..end_byte]);
                pos = end_byte;
                continue;
            }
            // Fonte diferente: fechar o actual e iniciar novo.
            result.push(current.take().unwrap());
        }

        current = Some(SubRun {
            text: text[pos..end_byte].to_owned(),
            candidate_idx,
        });
        pos = end_byte;
    }

    if let Some(cur) = current {
        result.push(cur);
    }

    result
}

pub(super) fn is_p1404_format_control(c: char) -> bool {
    matches!(
        c, '\u{2060}' | '\u{61c}' | '\u{200e}' | '\u{200f}'
            | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}'
    )
}

/// Script efectivo de `c` dado o script do segmento actual: scripts genéricos
/// herdam o script corrente para evitar fragmentação por pontuação/espaço.
fn effective_script(script: Script, current: Script) -> Script {
    if is_generic_script(script) && !is_generic_script(current) {
        current
    } else {
        script
    }
}

/// Byte offset imediatamente após a maior sequência de caracteres a partir de
/// `start` que partilham o mesmo script efectivo `current_script`.
fn next_script_boundary(text: &str, start: usize, current_script: Script) -> usize {
    let mut end = start;
    for (off, c) in text[start..].char_indices() {
        let script = effective_script(c.script(), current_script);
        if off > 0 && !is_compatible(script, current_script) {
            break;
        }
        end = start + off + c.len_utf8();
    }
    end
}

fn is_generic_script(script: Script) -> bool {
    matches!(script, Script::Unknown | Script::Common | Script::Inherited)
}

fn is_compatible(a: Script, b: Script) -> bool {
    is_generic_script(a) || is_generic_script(b) || a == b
}

#[cfg(test)]
mod primary_chain_reuse_tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use typst_core::entities::{
        duration::Duration,
        file_id::FileId,
        font_book::{Coverage, FontBook, FontFlags, FontStyle, FontWeight},
        font_list::FontFamily,
        regex::Regex,
        source::Source,
        world_types::{Bytes, Datetime, FileError, FileResult, Font, Library},
    };
    struct ProbeWorld {
        library: Library,
        book: FontBook,
        fonts: Vec<Font>,
        book_reads: AtomicUsize,
        blocked_slot: AtomicUsize,
    }
    impl World for ProbeWorld {
        fn library(&self) -> &Library {
            &self.library
        }
        fn book(&self) -> &FontBook {
            self.book_reads.fetch_add(1, Ordering::Relaxed);
            &self.book
        }
        fn main(&self) -> FileId {
            FileId::from_raw(std::num::NonZeroU16::new(1).unwrap())
        }
        fn source(&self, _: FileId) -> FileResult<Source> {
            Err(FileError::NotFound(Default::default()))
        }
        fn file(&self, _: FileId) -> FileResult<Bytes> {
            Err(FileError::NotFound(Default::default()))
        }
        fn font(&self, id: usize) -> Option<Font> {
            if self.blocked_slot.load(Ordering::Relaxed) == id {
                None
            } else {
                self.fonts.get(id).cloned()
            }
        }
        fn today(&self, _: Option<Duration>) -> Option<Datetime> {
            None
        }
    }
    fn world(reverse: bool) -> ProbeWorld {
        let load = |name: &str| {
            Font::from_data(
                std::fs::read(
                    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                        .join("fixtures/fonts")
                        .join(name),
                )
                .unwrap(),
            )
        };
        let regular = load("NimbusSans-Regular.otf");
        let mut entries = vec![
            ("Alpha", FontVariant::default(), regular.clone()),
            (
                "Alpha",
                FontVariant { weight: FontWeight::BOLD, ..Default::default() },
                regular.clone(),
            ),
            (
                "Alpha",
                FontVariant { style: FontStyle::Italic, ..Default::default() },
                regular.clone(),
            ),
            ("Beta", FontVariant::default(), regular),
            (
                "New Computer Modern Math",
                FontVariant::default(),
                load("NewCMMath-Book.otf"),
            ),
            ("Noto Sans", FontVariant::default(), load("NotoSans-Regular.ttf")),
        ];
        if reverse {
            entries.reverse();
        }
        let mut book = FontBook::new();
        let mut fonts = Vec::new();
        for (family, variant, font) in entries {
            book.push(FontInfo {
                family: family.into(),
                variant,
                flags: FontFlags::default(),
                coverage: Coverage::default(),
            });
            fonts.push(font);
        }
        ProbeWorld {
            library: Library::new(),
            book,
            fonts,
            book_reads: AtomicUsize::new(0),
            blocked_slot: AtomicUsize::new(usize::MAX),
        }
    }

    fn list(names: &[&str]) -> FontList {
        FontList::new(
            names
                .iter()
                .map(|name| FontFamily::new(ecow::EcoString::from(*name)))
                .collect(),
        )
        .unwrap()
    }
    fn slots(candidates: Vec<FontCandidate>) -> Vec<(usize, u16)> {
        candidates.into_iter().map(|c| (c.slot_idx, c.units_per_em)).collect()
    }
    fn resolve(
        world: &ProbeWorld,
        cache: &mut FaceCache,
        list: &FontList,
        variant: &FontVariant,
        math: bool,
    ) -> Vec<(usize, u16)> {
        slots(primary_candidates(world, list, variant, cache, math))
    }
    #[test]
    fn r3_geometry_math_table_does_not_change_text_mode() {
        let mut world = world(false);
        world.fonts[0] = Font::from_data(
            std::fs::read(
                std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("fixtures/fonts/DejaVuSans.ttf"),
            )
            .unwrap(),
        );
        assert!(ttf_parser::Face::parse(world.fonts[0].as_slice(), 0)
            .unwrap()
            .tables()
            .math
            .is_some());
        let mut cache = FaceCache::new();
        let families = list(&["Alpha"]);
        let variant = FontVariant::default();
        let plain = resolve(&world, &mut cache, &families, &variant, false);
        assert_eq!(plain, vec![(0, 2048)]);
        let math = resolve(&world, &mut cache, &families, &variant, true);
        assert!(math.iter().any(|(slot, _)| *slot == 4));
        assert_eq!(resolve(&world, &mut cache, &families, &variant, false), plain);
    }

    #[test]
    fn an_unknown_family_uses_the_common_text_chain_without_a_class_guess() {
        let mut world = world(false);
        let mut book = FontBook::new();
        for (index, info) in world.book.infos().iter().enumerate() {
            let mut info = info.clone();
            if index == 3 {
                info.family = "Libertinus Serif".into();
            }
            if index == 0 {
                info.family = "DejaVu Sans".into();
            }
            book.push(info);
        }
        world.book = book;
        let variant = FontVariant::default();
        for name in ["No Such Family", "No Such Serif Family"] {
            let mut cache = FaceCache::new();
            let chain = resolve(&world, &mut cache, &list(&[name]), &variant, false);
            assert_eq!(chain.first().map(|(slot, _)| *slot), Some(3), "{name}");
            assert!(chain.iter().all(|(slot, _)| *slot != 0), "{name}");
            let first = first_candidate(&world, &list(&[name]), &variant, &mut cache);
            assert_eq!(first.map(|c| c.slot_idx), Some(3), "{name}");
        }
    }

    #[test]
    fn repeated_primary_chain_avoids_new_catalog_queries() {
        let world = world(false);
        let mut cache = FaceCache::new();
        let list = list(&["Alpha"]);
        let variant = FontVariant::default();
        let expected = resolve(&world, &mut cache, &list, &variant, false);
        assert!(!expected.is_empty());
        let reads = world.book_reads.load(Ordering::Relaxed);
        for _ in 0..8 {
            assert_eq!(resolve(&world, &mut cache, &list, &variant, false), expected);
        }
        assert_eq!(
            world.book_reads.load(Ordering::Relaxed),
            reads,
            "identical primary requests must reuse selection"
        );
    }
    #[test]
    fn changed_families_variants_and_math_match_fresh_in_both_orders() {
        let world = world(false);
        let regex = FontList::new(vec![FontFamily::new_regex(
            Regex::new("Alpha|Beta").unwrap(),
            vec![],
        )])
        .unwrap();
        let cases = [
            (list(&["Alpha", "Beta"]), FontVariant::default(), false),
            (list(&["Beta", "Alpha"]), FontVariant::default(), false),
            (
                list(&["Alpha"]),
                FontVariant { weight: FontWeight::BOLD, ..Default::default() },
                false,
            ),
            (
                list(&["Alpha"]),
                FontVariant { style: FontStyle::Italic, ..Default::default() },
                false,
            ),
            (list(&["Missing", "Alpha"]), FontVariant::default(), false),
            (list(&["Alpha"]), FontVariant::default(), true),
            (list(&["New Computer Modern Math"]), FontVariant::default(), false),
            (regex, FontVariant::default(), false),
        ];
        for reverse in [false, true] {
            let mut cache = FaceCache::new();
            let order: Vec<_> = if reverse {
                cases.iter().rev().collect()
            } else {
                cases.iter().collect()
            };
            for (list, variant, math) in order {
                let fresh = resolve(&world, &mut FaceCache::new(), list, variant, *math);
                assert_eq!(resolve(&world, &mut cache, list, variant, *math), fresh);
                assert_eq!(resolve(&world, &mut cache, list, variant, *math), fresh);
            }
        }
    }
    #[test]
    fn failed_face_does_not_add_selection_negative_cache() {
        let blocked = world(false);
        blocked.blocked_slot.store(0, Ordering::Relaxed);
        let mut cache = FaceCache::new();
        let list = list(&["Alpha"]);
        let variant = FontVariant::default();
        let expected = resolve(&blocked, &mut cache, &list, &variant, false);
        assert!(!expected.iter().any(|x| x.0 == 0));
        let reads = blocked.book_reads.load(Ordering::Relaxed);
        assert_eq!(resolve(&blocked, &mut cache, &list, &variant, false), expected);
        assert!(
            blocked.book_reads.load(Ordering::Relaxed) > reads,
            "partial requests must still query catalog"
        );
        let broken = Font::from_data(vec![0, 1, 2]);
        let mut invalid = world(false);
        invalid.fonts[0] = broken;
        let mut cache = FaceCache::new();
        resolve(&invalid, &mut cache, &list, &variant, false);
        let reads = invalid.book_reads.load(Ordering::Relaxed);
        resolve(&invalid, &mut cache, &list, &variant, false);
        assert!(invalid.book_reads.load(Ordering::Relaxed) > reads);

        let mut empty = world(false);
        empty.book = FontBook::new();
        empty.fonts.clear();
        let mut cache = FaceCache::new();
        assert!(resolve(&empty, &mut cache, &list, &variant, false).is_empty());
        let reads = empty.book_reads.load(Ordering::Relaxed);
        assert!(resolve(&empty, &mut cache, &list, &variant, false).is_empty());
        assert!(empty.book_reads.load(Ordering::Relaxed) > reads);
    }
    #[test]
    fn new_face_cache_does_not_inherit_previous_world_slots() {
        let first = world(false);
        let second = world(true);
        let list = list(&["Alpha"]);
        let variant = FontVariant::default();
        let a = resolve(&first, &mut FaceCache::new(), &list, &variant, false);
        let b = resolve(&second, &mut FaceCache::new(), &list, &variant, false);
        assert_eq!(a[0].0, 0);
        assert_eq!(b[0].0, 5);
    }
    #[test]
    fn first_query_repeated_shaper_does_not_publish_partial_chain() {
        let w = world(false);
        let mut c = FaceCache::new();
        let l = list(&["Alpha", "Beta"]);
        let v = FontVariant::default();
        let first = first_candidate(&w, &l, &v, &mut c).unwrap();
        let n = w.book_reads.load(Ordering::Relaxed);
        assert!(n > 0);
        for _ in 0..8 {
            assert_eq!(
                first_candidate(&w, &l, &v, &mut c).unwrap().slot_idx,
                first.slot_idx
            );
        }
        assert_eq!(
            w.book_reads.load(Ordering::Relaxed),
            n,
            "first-query hit must not repeat catalog selection"
        );
        let full = resolve(&w, &mut c, &l, &v, false);
        assert!(full.len() > 1);
        assert_eq!(full, resolve(&w, &mut FaceCache::new(), &l, &v, false));
    }
    #[test]
    fn first_query_shaper_keys_worlds_and_failed_faces_stay_independent() {
        let w = world(false);
        let mut c = FaceCache::new();
        for (l, v) in [
            (list(&["Alpha"]), FontVariant::default()),
            (
                list(&["Alpha"]),
                FontVariant { weight: FontWeight::BOLD, ..Default::default() },
            ),
            (list(&["Beta", "Alpha"]), FontVariant::default()),
            (list(&["Alpha", "Beta"]), FontVariant::default()),
        ] {
            let expected =
                first_candidate(&w, &l, &v, &mut FaceCache::new()).unwrap().slot_idx;
            assert_eq!(first_candidate(&w, &l, &v, &mut c).unwrap().slot_idx, expected);
            assert_eq!(first_candidate(&w, &l, &v, &mut c).unwrap().slot_idx, expected);
        }
        let other = world(true);
        let l = list(&["Alpha"]);
        let v = FontVariant::default();
        assert_eq!(
            first_candidate(&other, &l, &v, &mut FaceCache::new())
                .unwrap()
                .slot_idx,
            5
        );
        let blocked = world(false);
        blocked.blocked_slot.store(0, Ordering::Relaxed);
        let mut c = FaceCache::new();
        let l = list(&["Alpha", "Beta"]);
        assert_eq!(first_candidate(&blocked, &l, &v, &mut c).unwrap().slot_idx, 3);
        let n = blocked.book_reads.load(Ordering::Relaxed);
        first_candidate(&blocked, &l, &v, &mut c);
        assert!(
            blocked.book_reads.load(Ordering::Relaxed) > n,
            "failed face must not create a new selection cache"
        );
    }
}

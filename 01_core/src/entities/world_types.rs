//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/entities/world_types.md
//! @prompt-hash 5b1fe151
//! @layer L1
//! @updated 2026-10-05

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use comemo::{Track, Tracked, Validate};

use super::file_id::FileId;
use super::source_result::{
    Message, MessageArg, MessageKey, SourceDiagnostic, SourceResult,
};
use super::span::Span;

/// Conteúdo binário de um ficheiro carregado.
/// Interior provisório — pode mudar de `Vec<u8>` para o tipo real no Passo 5.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Bytes(Vec<u8>);

impl Bytes {
    pub fn new(data: Vec<u8>) -> Self {
        Self(data)
    }
    pub fn as_slice(&self) -> &[u8] {
        &self.0
    }
    pub fn len(&self) -> usize {
        self.0.len()
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

/// Fonte tipográfica carregada.
/// P937 — pode conter bytes em memória (fontes embutidas / faces extraídas de
/// .ttc) ou um mmap criado por L3 (fontes do disco). L1 nunca cria mmap.
#[derive(Clone)]
pub enum Font {
    Vec(Arc<Vec<u8>>),
    Mmap(Arc<memmap2::Mmap>),
}

impl Font {
    /// Constrói a partir de um `Vec<u8>` (fontes embutidas, faces extraídas).
    pub fn from_data(data: Vec<u8>) -> Self {
        Self::Vec(Arc::new(data))
    }

    /// Constrói a partir de um mmap já criado por L3.
    pub fn from_mmap(mmap: Arc<memmap2::Mmap>) -> Self {
        Self::Mmap(mmap)
    }

    /// Devolve os bytes como slice.
    pub fn as_slice(&self) -> &[u8] {
        match self {
            Self::Vec(arc) => arc.as_slice(),
            Self::Mmap(arc) => arc.as_ref(),
        }
    }
}

impl std::fmt::Debug for Font {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Font").field("len", &self.as_slice().len()).finish()
    }
}

impl PartialEq for Font {
    fn eq(&self, other: &Self) -> bool {
        self.as_slice() == other.as_slice()
    }
}

impl Eq for Font {}

impl std::hash::Hash for Font {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.as_slice().hash(state);
    }
}

/// Biblioteca de valores e funções do Typst — âmbito base do documento.
/// **P772n**: `global` é um `Scope` real (stdlib, cores predefinidas,
/// `std`, `text`, elementos de utilizador). Consultado só por leitura via
/// `Scopes::get`/`base` (`rules/scopes.rs`) — nunca por `Scopes::get_mut`,
/// o que torna estes bindings estruturalmente imutáveis sem precisar de
/// nenhuma flag em `Binding` (fecha P772l §2.3, `cannot_mutate_constant`).
#[derive(Debug, Default)]
pub struct Library {
    pub global: super::scope::Scope,
}

impl Library {
    /// `global` vazio — usado pelos mocks de `World` em testes que não
    /// exercitam eval/stdlib.
    pub fn new() -> Self {
        Self::default()
    }

    /// Construtor usado pelo bootstrap real do avaliador
    /// (`eval/mod.rs`, `eval/modules.rs`).
    pub fn with_global(mut global: super::scope::Scope) -> Self {
        global.mark_standard();
        Self { global }
    }
}

/// Data e hora para o método `today()` de `World`.
/// Wrapper sobre `Option<time::Date>` + `Option<time::Time>` — ADR-0021.
/// `time::OffsetDateTime::now_utc()` não entra em L1 — fica em L3.
///
/// **P843 (F5)** — a data passa a ser opcional: o constructor `datetime(...)`
/// do vanilla aceita só-hora (`Datetime::Time`), medido em
/// `temp/p843/f5_time_only.typ`. Pelo menos um dos dois é `Some`
/// (invariante garantida pelos construtores).
#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
pub struct Datetime {
    date: Option<time::Date>,
    time: Option<time::Time>,
}

impl Datetime {
    /// Cria Datetime a partir de componentes de data.
    /// Retorna None se a data não for válida no calendário gregoriano.
    pub fn new_date(year: i32, month: u8, day: u8) -> Option<Self> {
        let month = time::Month::try_from(month).ok()?;
        let date = time::Date::from_calendar_date(year, month, day).ok()?;
        Some(Self { date: Some(date), time: None })
    }

    /// Cria Datetime apenas com componentes de hora (`Datetime::Time` do
    /// vanilla — P843).
    /// Retorna None se a hora não for válida.
    pub fn new_time(hour: u8, minute: u8, second: u8) -> Option<Self> {
        let time = time::Time::from_hms(hour, minute, second).ok()?;
        Some(Self { date: None, time: Some(time) })
    }

    /// Cria Datetime com componentes de data e hora.
    /// Retorna None se a data ou hora não forem válidas.
    pub fn new_datetime(
        year: i32,
        month: u8,
        day: u8,
        hour: u8,
        minute: u8,
        second: u8,
    ) -> Option<Self> {
        let month = time::Month::try_from(month).ok()?;
        let date = time::Date::from_calendar_date(year, month, day).ok()?;
        let time = time::Time::from_hms(hour, minute, second).ok()?;
        Some(Self { date: Some(date), time: Some(time) })
    }

    /// Construtor directo a partir de partes já validadas (data e/ou hora).
    /// Usado pelo constructor `datetime(...)` (P843), que já validou cada
    /// componente com as mensagens do vanilla.
    pub fn from_parts(
        date: Option<time::Date>,
        time: Option<time::Time>,
    ) -> Option<Self> {
        if date.is_none() && time.is_none() {
            return None;
        }
        Some(Self { date, time })
    }

    pub fn year(&self) -> Option<i32> {
        self.date.map(|d| d.year())
    }
    pub fn month(&self) -> Option<u8> {
        self.date.map(|d| d.month() as u8)
    }
    pub fn day(&self) -> Option<u8> {
        self.date.map(|d| d.day())
    }
    pub fn hour(&self) -> Option<u8> {
        self.time.map(|t| t.hour())
    }
    pub fn minute(&self) -> Option<u8> {
        self.time.map(|t| t.minute())
    }
    pub fn second(&self) -> Option<u8> {
        self.time.map(|t| t.second())
    }

    /// Dia da semana: 1=Segunda … 7=Domingo (ISO 8601). `None` se não houver
    /// data (datetime só-hora, P843).
    pub fn weekday(&self) -> Option<u8> {
        self.date.map(|d| d.weekday().number_from_monday())
    }

    /// Dia ordinal do ano (1–365/366), ou `None` para datetime só-hora.
    pub fn ordinal(&self) -> Option<u16> {
        self.date.map(|d| d.ordinal())
    }

    /// `date`, `time` or `datetime`, as the language names the kinds.
    pub fn kind(&self) -> &'static str {
        match (self.date, self.time) {
            (Some(_), Some(_)) => "datetime",
            (Some(_), None) => "date",
            (None, _) => "time",
        }
    }

    /// The value moved by `nanos`. A date gains a time only when the result
    /// is not at midnight; a time wraps around the day. `None` when the
    /// date leaves the supported calendar.
    pub fn shifted(&self, nanos: i128) -> Option<Self> {
        let day_nanos = NANOS_PER_DAY;
        let clock = self.time.map_or(0, time_nanos);
        let Some(date) = self.date else {
            let wrapped = (clock + nanos).rem_euclid(day_nanos);
            return Some(Self { date: None, time: Some(time_from_nanos(wrapped)?) });
        };
        let total = clock.checked_add(nanos)?;
        let days = i64::try_from(total.div_euclid(day_nanos)).ok()?;
        let rest = total.rem_euclid(day_nanos);
        let (year, month, day) =
            civil_from_days(days_from_civil(&date).checked_add(days)?);
        let month = time::Month::try_from(month).ok()?;
        let date =
            time::Date::from_calendar_date(i32::try_from(year).ok()?, month, day).ok()?;
        let time = if self.time.is_none() && rest == 0 {
            None
        } else {
            Some(time_from_nanos(rest)?)
        };
        Some(Self { date: Some(date), time })
    }

    /// The nanoseconds from `other` to `self`; `None` when they are not of one kind.
    pub fn since(&self, other: &Self) -> Option<i128> {
        if self.kind() != other.kind() {
            return None;
        }
        let at = |value: &Self| {
            value
                .date
                .map_or(0, |date| i128::from(days_from_civil(&date)) * NANOS_PER_DAY)
                + value.time.map_or(0, time_nanos)
        };
        Some(at(self) - at(other))
    }
}

const NANOS_PER_DAY: i128 = 86_400 * 1_000_000_000;

fn time_nanos(time: time::Time) -> i128 {
    (i128::from(time.hour()) * 3600
        + i128::from(time.minute()) * 60
        + i128::from(time.second()))
        * 1_000_000_000
}

fn time_from_nanos(nanos: i128) -> Option<time::Time> {
    let seconds = nanos / 1_000_000_000;
    time::Time::from_hms(
        u8::try_from(seconds / 3600).ok()?,
        u8::try_from(seconds / 60 % 60).ok()?,
        u8::try_from(seconds % 60).ok()?,
    )
    .ok()
}

/// Days since 1970-01-01 in the proleptic Gregorian calendar.
fn days_from_civil(date: &time::Date) -> i64 {
    let (mut year, month, day) =
        (i64::from(date.year()), i64::from(date.month() as u8), i64::from(date.day()));
    if month <= 2 {
        year -= 1;
    }
    let era = year.div_euclid(400);
    let year_of_era = year - era * 400;
    let day_of_year = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    let day_of_era =
        year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

/// The calendar date `days` after 1970-01-01.
fn civil_from_days(days: i64) -> (i64, u8, u8) {
    let days = days + 719_468;
    let era = days.div_euclid(146_097);
    let day_of_era = days - era * 146_097;
    let year_of_era = (day_of_era - day_of_era / 1460 + day_of_era / 36_524
        - day_of_era / 146_096)
        / 365;
    let day_of_year =
        day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted_month = (5 * day_of_year + 2) / 153;
    let day = (day_of_year - (153 * shifted_month + 2) / 5 + 1) as u8;
    let month =
        if shifted_month < 10 { shifted_month + 3 } else { shifted_month - 9 } as u8;
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    (year, month, day)
}

/// A file could not be read, following the language's `FileError` (ADR-0133).
/// It carries keys and typed arguments, never text: [`FileError::message`]
/// gives the [`Message`] that L2 renders.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum FileError {
    /// A file was not found at this path.
    NotFound(PathBuf),
    /// A file could not be accessed.
    AccessDenied,
    /// A directory was found, but a file was expected.
    IsDirectory,
    /// The file is not a Typst source file, but should have been.
    NotSource,
    /// The file was not valid UTF-8, but should have been.
    InvalidUtf8,
    /// Another error; the optional message gives the reason, if known. Text
    /// from the operating system is carried as an `External` argument.
    Other(Option<Message>),
    /// Crystalline-only: a failure of the compiler's own, shown as its own
    /// message without the `failed to load file` wrapper (for example a
    /// poisoned lock).
    Keyed(Message),
}

impl FileError {
    /// The error as a keyed message, for L2 to render.
    pub fn message(&self) -> Message {
        match self {
            Self::NotFound(path) => Message::new(
                MessageKey::FileNotFound,
                vec![MessageArg::Text(path.display().to_string())],
            ),
            Self::AccessDenied => Message::plain(MessageKey::FileAccessDenied),
            Self::IsDirectory => Message::plain(MessageKey::FileIsDirectory),
            Self::NotSource => Message::plain(MessageKey::FileNotSource),
            Self::InvalidUtf8 => Message::plain(MessageKey::FileInvalidUtf8),
            Self::Other(None) => Message::plain(MessageKey::FailedToLoadFile),
            Self::Other(Some(reason)) => Message::new(
                MessageKey::FailedToLoadFileWith,
                vec![MessageArg::Nested(Box::new(reason.clone()))],
            ),
            Self::Keyed(message) => message.clone(),
        }
    }
}

/// Resultado de uma operação de ficheiro.
pub type FileResult<T> = Result<T, FileError>;

/// Vtable de execução do compilador Typst.
///
/// Stub — migração após Content e Func estarem em L1. ADR-0017.
/// No original: macro-generated struct com fn pointers para eval_string,
/// eval_closure, realize, layout_frame, etc.
pub struct Routines(());

impl Routines {
    pub fn new() -> Self {
        Self(())
    }
}

impl Default for Routines {
    fn default() -> Self {
        Self::new()
    }
}

/// Rastreia o span sob inspecção para diagnósticos ricos.
///
/// Paridade com `Traced` do Typst vanilla (ADR-0033). `Default` corresponde
/// a "não rastrear nada"; `new(span)` embrulha um span a rastrear.
#[derive(Default)]
pub struct Traced(Option<Span>);

impl Traced {
    /// Embrulha um `Span` a rastrear.
    ///
    /// Para não rastrear nada, usar `Traced::default()`.
    pub fn new(traced: Span) -> Self {
        Self(Some(traced))
    }
}

#[comemo::track]
impl Traced {
    /// Devolve o span rastreado _se_ pertence ao ficheiro dado, `None`
    /// caso contrário.
    ///
    /// Filtrar por ficheiro garante que só resultados da fonte com o span
    /// rastreado são invalidados pelo `comemo`.
    pub fn get(&self, id: FileId) -> Option<Span> {
        if self.0.and_then(Span::id) == Some(id) {
            self.0
        } else {
            None
        }
    }
}

// B3 (Lote F-2, P335): o stub morto `Styles(())` foi **removido**. A chain de
// estilo real é `entities::style::Styles` + `entities::style_chain::StyleChain`
// (esta última agora com o canal aberto `custom_props` das `Set*`). O stub não
// tinha uso externo (só um smoke-test próprio, também removido).

/// Rota de compilação usada para detectar imports cíclicos e aninhamento
/// excessivo.
///
/// Paridade com `Route` do Typst vanilla (ADR-0033). Cada segmento é um
/// elo numa lista ligada imutável: o segmento actual referencia o pai
/// através de `outer: Option<Tracked<'a, Self>>`, tal como o vanilla
/// (`engine.rs:251`). A travessia via `contains`/`within` é mediada pelo
/// proxy `Tracked` do `comemo` (ADR-0001).
pub struct Route<'a> {
    /// Segmento pai, se existir.
    ///
    /// Parametrizamos a `Constraint` via `Route<'static>` — pattern
    /// documentado na docstring do `comemo::Tracked` para habilitar
    /// covariância em cadeias `Tracked<'a, Self>`. Sem este override
    /// o `Tracked` seria invariante em `T` e o encadeamento recursivo
    /// de `Route::extend` não compilaria. Equivale ao truque do
    /// vanilla com `<Route<'static> as Track>::Call`, adaptado à API
    /// de `comemo 0.4.0`.
    outer: Option<Tracked<'a, Self, <Route<'static> as Validate>::Constraint>>,
    /// Definido quando o segmento foi inserido na entrada de avaliação de
    /// um módulo.
    id: Option<FileId>,
    /// Contribuição deste segmento para a profundidade total da rota. Soma
    /// com os `len` dos segmentos `outer`.
    len: usize,
    /// Upper bound estabelecido para o comprimento da cadeia parente.
    ///
    /// Não guardamos o comprimento exacto — isso anularia o reuso de cache
    /// do `comemo` para profundidades distintas mas ambas não-excedentes.
    upper: AtomicUsize,
}

impl<'a> Route<'a> {
    /// Cria um segmento de rota raiz, vazio.
    pub fn root() -> Self {
        Self {
            id: None,
            outer: None,
            len: 0,
            upper: AtomicUsize::new(0),
        }
    }

    /// Estende a rota com um novo segmento de comprimento 1.
    pub fn extend(outer: Tracked<'a, Self>) -> Self {
        Route {
            outer: Some(outer),
            id: None,
            len: 1,
            upper: AtomicUsize::new(usize::MAX),
        }
    }

    /// Anota o segmento com o `FileId` do módulo em avaliação.
    pub fn with_id(self, id: FileId) -> Self {
        Self { id: Some(id), ..self }
    }

    /// Zera a contribuição deste segmento para a profundidade.
    pub fn unnested(self) -> Self {
        Self { len: 0, ..self }
    }

    /// Começa a rastrear esta rota.
    ///
    /// Em comparação com `Track::track`, salta este elo se o segmento
    /// actual não contribui com `id` nem com `len` — optimização de cache
    /// do `comemo`.
    pub fn track(&self) -> Tracked<'_, Self> {
        let contributes_no_local_state = self.id.is_none() && self.len == 0;
        match self.outer {
            Some(outer) if contributes_no_local_state => outer,
            _ => Track::track(self),
        }
    }

    /// Incrementa a profundidade contribuída por este segmento.
    pub fn increase(&mut self) {
        self.len += 1;
    }

    /// Decrementa a profundidade contribuída por este segmento.
    pub fn decrease(&mut self) {
        self.len -= 1;
    }
}

/// Limites de profundidade. Distintos para que, mesmo quando show-rule e
/// call-checks se alternam, o erro de show-rule seja sempre emitido antes
/// dos outros (precedência por menor limite).
impl Route<'_> {
    /// Profundidade máxima de show rules aninhadas.
    pub const MAX_SHOW_RULE_DEPTH: usize = 64;

    /// Profundidade máxima de layout aninhado.
    pub const MAX_LAYOUT_DEPTH: usize = 72;

    /// Profundidade máxima de HTML aninhado.
    pub const MAX_HTML_DEPTH: usize = 72;

    /// Profundidade máxima de chamadas de função.
    pub const MAX_CALL_DEPTH: usize = 80;
}

/// Verifica o limite de show rules a partir de um proxy `Tracked<Route>`.
///
/// Os `check_*_depth` do vanilla são métodos sobre `&Route`; no cristalino,
/// as funções do eval só têm acesso a `Tracked<'r, Route<'r>>` (o Route é
/// propagado covariante, ADR-0036). Como `Tracked` só expõe métodos do
/// bloco `#[comemo::track]`, estas verificações são funções livres que
/// usam `within` (tracked) e constroem o diagnóstico externamente.
pub fn check_show_depth(route: Tracked<'_, Route<'_>>) -> SourceResult<()> {
    if !route.within(Route::MAX_SHOW_RULE_DEPTH) {
        return Err(vec![SourceDiagnostic::error(
            Span::detached(),
            Message::new(MessageKey::MaxShowRuleDepth, vec![]),
        )
        .with_hint(Message::new(MessageKey::MaybeShowRuleMatchesOwnOutput, vec![]))
        .with_hint(Message::new(MessageKey::MaybeTooDeeplyNested, vec![]))]);
    }
    Ok(())
}

/// Verifica o limite de layout — paridade com `typst-layout/src/flow/mod.rs:143`.
pub fn check_layout_depth(route: Tracked<'_, Route<'_>>) -> SourceResult<()> {
    if !route.within(Route::MAX_LAYOUT_DEPTH) {
        return Err(vec![SourceDiagnostic::error(
            Span::detached(),
            Message::new(MessageKey::MaxLayoutDepth, vec![]),
        )
        .with_hint(Message::new(MessageKey::TryReduceLayoutNesting, vec![]))]);
    }
    Ok(())
}

/// Verifica o limite de HTML — paridade com `typst-html/src/fragment.rs:66`.
pub fn check_html_depth(route: Tracked<'_, Route<'_>>) -> SourceResult<()> {
    if !route.within(Route::MAX_HTML_DEPTH) {
        return Err(vec![SourceDiagnostic::error(
            Span::detached(),
            Message::new(MessageKey::MaxHtmlDepth, vec![]),
        )
        .with_hint(Message::new(MessageKey::TryReduceHtmlNesting, vec![]))]);
    }
    Ok(())
}

/// Verifica o limite de chamadas — paridade com `typst-eval/src/call.rs:33`.
pub fn check_call_depth(route: Tracked<'_, Route<'_>>) -> SourceResult<()> {
    if !route.within(Route::MAX_CALL_DEPTH) {
        return Err(vec![SourceDiagnostic::error(
            Span::detached(),
            Message::new(MessageKey::MaxCallDepth, vec![]),
        )]);
    }
    Ok(())
}

#[comemo::track]
#[allow(clippy::needless_lifetimes)]
impl<'a> Route<'a> {
    /// Verifica se o `id` faz parte da rota (segmento actual ou cadeia
    /// `outer`).
    pub fn contains(&self, id: FileId) -> bool {
        self.id == Some(id) || self.outer.is_some_and(|outer| outer.contains(id))
    }

    /// Verifica se a profundidade total da rota é ≤ `depth`.
    pub fn within(&self, depth: usize) -> bool {
        // Só precisamos de atomicidade, não de sincronização com outras
        // operações — `Relaxed` é suficiente.
        let upper = self.upper.load(Ordering::Relaxed);
        if upper.saturating_add(self.len) <= depth {
            return true;
        }

        match self.outer {
            Some(_) if depth < self.len => false,
            Some(outer) => {
                let within = outer.within(depth - self.len);
                if within && depth < upper {
                    // Não queremos aumentar acidentalmente o upper bound,
                    // daí o compare-exchange.
                    self.upper
                        .compare_exchange(
                            upper,
                            depth,
                            Ordering::Relaxed,
                            Ordering::Relaxed,
                        )
                        .ok();
                }
                within
            }
            None => true,
        }
    }
}

impl Default for Route<'_> {
    fn default() -> Self {
        Self::root()
    }
}

impl Clone for Route<'_> {
    fn clone(&self) -> Self {
        Self {
            outer: self.outer,
            id: self.id,
            len: self.len,
            upper: AtomicUsize::new(self.upper.load(Ordering::Relaxed)),
        }
    }
}

// `Sink` materializado no Passo 104 (ADR-0042) — ver
// `01_core/src/entities/sink.rs`. Re-exportado aqui para preservar
// o path histórico `entities::world_types::Sink` usado pela
// assinatura `eval(_sink: TrackedMut<Sink>)`.
pub use crate::entities::sink::Sink;

// Bloco tracked — canal de warnings via `TrackedMut<Sink>` (ADR-0043,
// Passo 106; estendido no 107 para incluir hint). `warn_note` delega
// para a API não-tracked em `sink.rs` para preservar dedup. Args `Span`
// (Hash+Copy) e `&str` (Hash) são compatíveis com comemo tracking;
// convenção: `hint == ""` significa "sem hint" (evita `Option<&str>`
// que o macro `#[comemo::track]` não aceita por falta de elisão). A API
// `Sink::warn(diag)` não-tracked permanece disponível para callers com
// `&mut Sink` directo.
#[comemo::track]
impl Sink {
    /// Emite warning via canal tracked (ADR-0043, Passo 106; extensão
    /// Passo 107: parâmetro `hint`). Usado pelo `eval()` e pelas
    /// funções internas `eval_*` que só têm `&mut TrackedMut<Sink>`
    /// (`&mut Sink` não é obtível de `TrackedMut` sem perder tracking).
    ///
    /// Convenção: `hint == ""` = sem hint. Para warnings complexos
    /// (múltiplos hints, severity custom, trace), usar a API não-tracked
    /// `Sink::warn(diag)` via `&mut Sink` directo.
    pub(crate) fn warn_diagnostic(
        &mut self,
        diagnostic: crate::entities::source_result::SourceDiagnostic,
    ) {
        self.record(diagnostic);
    }
}

/// Contexto central de compilação.
///
/// Stub — no original: Routines + TrackedWorld + Introspector + Traced + Sink + Route.
/// ADR-0017: tipo real quando os campos migrarem.
pub struct Engine(());

impl Engine {
    pub fn new() -> Self {
        Self(())
    }
}

impl Default for Engine {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bytes_new_and_slice() {
        let b = Bytes::new(vec![1, 2, 3]);
        assert_eq!(b.as_slice(), &[1u8, 2, 3]);
        assert_eq!(b.len(), 3);
        assert!(!b.is_empty());
    }

    #[test]
    fn bytes_empty() {
        let b = Bytes::new(vec![]);
        assert!(b.is_empty());
        assert_eq!(b.len(), 0);
    }

    #[test]
    fn file_error_not_found_is_keyed_with_the_path() {
        let message = FileError::NotFound(PathBuf::from("a/b.typ")).message();
        assert_eq!(message.key, MessageKey::FileNotFound);
        assert_eq!(message.args, vec![MessageArg::Text("a/b.typ".into())]);
    }

    #[test]
    fn file_error_variants_map_to_their_keys() {
        let key = |error: FileError| error.message().key;
        assert_eq!(key(FileError::AccessDenied), MessageKey::FileAccessDenied);
        assert_eq!(key(FileError::IsDirectory), MessageKey::FileIsDirectory);
        assert_eq!(key(FileError::NotSource), MessageKey::FileNotSource);
        assert_eq!(key(FileError::InvalidUtf8), MessageKey::FileInvalidUtf8);
        assert_eq!(key(FileError::Other(None)), MessageKey::FailedToLoadFile);
    }

    #[test]
    fn file_error_other_nests_its_reason_and_keyed_stands_alone() {
        let reason = Message::external("custom");
        let other = FileError::Other(Some(reason.clone())).message();
        assert_eq!(other.key, MessageKey::FailedToLoadFileWith);
        assert_eq!(other.args, vec![MessageArg::Nested(Box::new(reason.clone()))]);
        assert_eq!(FileError::Keyed(reason.clone()).message(), reason);
    }

    // ── Datetime ──────────────────────────────────────────────────────────────

    #[test]
    fn datetime_date_valida() {
        let d = Datetime::new_date(2026, 3, 27).unwrap();
        assert_eq!(d.year(), Some(2026));
        assert_eq!(d.month(), Some(3));
        assert_eq!(d.day(), Some(27));
        assert!(d.hour().is_none());
    }

    #[test]
    fn datetime_month_invalido() {
        assert!(Datetime::new_date(2026, 0, 1).is_none());
        assert!(Datetime::new_date(2026, 13, 1).is_none());
    }

    #[test]
    fn datetime_day_invalido_para_mes() {
        // Fevereiro 2026 tem 28 dias (2026 não é bissexto)
        assert!(Datetime::new_date(2026, 2, 29).is_none());
        // 2024 foi bissexto
        assert!(Datetime::new_date(2024, 2, 29).is_some());
    }

    #[test]
    fn datetime_com_hora() {
        let d = Datetime::new_datetime(2026, 3, 27, 14, 30, 0).unwrap();
        assert_eq!(d.hour(), Some(14));
        assert_eq!(d.minute(), Some(30));
        assert_eq!(d.second(), Some(0));
    }

    #[test]
    fn datetime_weekday_segunda() {
        // 2026-03-23 foi segunda-feira
        let d = Datetime::new_date(2026, 3, 23).unwrap();
        assert_eq!(d.weekday(), Some(1)); // ISO 8601: Segunda = 1
    }

    #[test]
    fn datetime_roundtrip() {
        let d = Datetime::new_date(2026, 12, 31).unwrap();
        assert_eq!(d.year(), Some(2026));
        assert_eq!(d.month(), Some(12));
        assert_eq!(d.day(), Some(31));
    }

    // ── Engine type stubs ──────────────────────────────────────────────────────

    #[test]
    fn routines_stub_exists() {
        // Contrato correcto — stub opaco compila e existe como tipo
        let _ = Routines::new();
    }

    #[test]
    fn traced_stub_exists() {
        let _ = Traced::default();
    }

    // ── Traced (ADR-0033, paridade com vanilla) ───────────────────────────────

    #[test]
    fn traced_default_retorna_none() {
        // Default = "não rastrear nada": get devolve None para qualquer FileId.
        use std::num::NonZeroU16;
        let id = FileId::from_raw(NonZeroU16::new(7).unwrap());
        assert_eq!(Traced::default().get(id), None);
    }

    #[test]
    fn traced_com_span_preserva_valor() {
        use std::num::NonZeroU16;
        let file = FileId::from_raw(NonZeroU16::new(3).unwrap());
        let other = FileId::from_raw(NonZeroU16::new(4).unwrap());
        let span = Span::from_number(file, 42).unwrap();

        let t = Traced::new(span);
        // get(mesmo ficheiro) devolve o span rastreado.
        assert_eq!(t.get(file), Some(span));
        // get(ficheiro diferente) devolve None — filtro por FileId.
        assert_eq!(t.get(other), None);
    }

    #[test]
    fn traced_integra_com_comemo_track() {
        // `#[comemo::track]` gera `.track()` que devolve `Tracked<'_, Traced>`.
        // O teste é compile-time: a chamada abaixo só compila se o trait existe.
        use comemo::Track;
        let t = Traced::default();
        let _tracked: comemo::Tracked<'_, Traced> = t.track();
    }

    #[test]
    fn route_stub_exists() {
        let _ = Route::root();
    }

    // ── Route (ADR-0033, paridade com vanilla) ────────────────────────────────

    fn file(n: u16) -> FileId {
        use std::num::NonZeroU16;
        FileId::from_raw(NonZeroU16::new(n).unwrap())
    }

    #[test]
    fn route_root_nao_contem_nenhum_ficheiro() {
        // Segmento raiz: id=None, outer=None. Nada pertence à rota.
        let r = Route::root();
        assert!(!r.contains(file(1)));
        assert!(!r.contains(file(42)));
    }

    #[test]
    fn route_com_id_contem_proprio_id() {
        let fid = file(3);
        let r = Route::root().with_id(fid);
        assert!(r.contains(fid));
        assert!(!r.contains(file(4)));
    }

    #[test]
    fn route_extend_adiciona_ao_stack() {
        // parent tem id=1; child extende-o via .track() e ganha id=2.
        // Após extend, a cadeia contém ambos os ids.
        let parent = Route::root().with_id(file(1));
        let child = Route::extend(parent.track()).with_id(file(2));
        assert!(child.contains(file(1)), "id do pai deve ser visível via outer");
        assert!(child.contains(file(2)), "id próprio deve estar presente");
        assert!(!child.contains(file(3)));
    }

    #[test]
    fn route_contains_detecta_ciclo() {
        // Cenário: A importa B que tenta importar A novamente.
        // A cadeia é A → B; contains(A) na cadeia devolve true — ciclo.
        let a = Route::root().with_id(file(10));
        let b = Route::extend(a.track()).with_id(file(11));
        assert!(b.contains(file(10)), "contains detecta A na cadeia B←A");
    }

    #[test]
    fn route_increase_decrease_equilibrado() {
        let mut r = Route::root();
        r.increase();
        r.increase();
        r.increase();
        r.decrease();
        r.decrease();
        r.decrease();
        // Sem API pública para ler `len`; inferimos o estado via `within`:
        // após equilibrar increases/decreases, a profundidade actual é a
        // inicial (0), logo `within(0)` é true.
        assert!(r.within(0), "increase/decrease equilibrados repõem a profundidade");
    }

    #[test]
    fn route_check_depth_rejeita_profundidade_excessiva() {
        // `within` só aplica o limite quando existe um pai — no segmento
        // raiz isolado, qualquer profundidade passa (paridade com vanilla
        // `engine.rs:419`: `None => true`). Construímos um segmento filho
        // e inflamos o `len` acima de MAX_SHOW_RULE_DEPTH.
        let parent = Route::root();
        let mut child = Route::extend(parent.track());
        // `extend` inicia com len=1; incrementamos até ultrapassar o limite.
        for _ in 0..Route::MAX_SHOW_RULE_DEPTH {
            child.increase();
        }
        // child.len = 1 + 64 = 65 > MAX_SHOW_RULE_DEPTH.
        // `check_show_depth` é função livre desde Passo 93 — recebe
        // `Tracked<Route>` porque o eval só tem acesso à Route por proxy.
        assert!(
            check_show_depth(child.track()).is_err(),
            "check_show_depth deve rejeitar profundidade > MAX_SHOW_RULE_DEPTH"
        );
        let diags = check_show_depth(child.track()).unwrap_err();
        assert!(
            diags[0].described() == "MaxShowRuleDepth",
            "mensagem identifica a categoria excedida"
        );
    }

    // ── check_*_depth free functions (Passo 93, DEBT-45 parcial) ──────────────

    #[test]
    fn check_call_depth_rejeita_chain_excessiva() {
        // Paridade com `typst-eval/src/call.rs:33`: MAX_CALL_DEPTH = 80.
        // Inflamos o len de um segmento filho acima do limite.
        let parent = Route::root();
        let mut child = Route::extend(parent.track());
        for _ in 0..Route::MAX_CALL_DEPTH {
            child.increase();
        }
        // child.len = 1 + 80 = 81 > MAX_CALL_DEPTH.
        assert!(
            check_call_depth(child.track()).is_err(),
            "check_call_depth deve rejeitar profundidade > MAX_CALL_DEPTH"
        );
        let diags = check_call_depth(child.track()).unwrap_err();
        assert!(
            diags[0].described() == "MaxCallDepth",
            "mensagem identifica a categoria excedida"
        );
    }

    #[test]
    fn check_funcoes_livres_aceitam_route_raiz() {
        // Smoke test: todas as 4 funções livres aceitam root().track()
        // e devolvem Ok — root isolado nunca excede limite (outer=None).
        let r = Route::root();
        assert!(check_show_depth(r.track()).is_ok());
        assert!(check_layout_depth(r.track()).is_ok());
        assert!(check_html_depth(r.track()).is_ok());
        assert!(check_call_depth(r.track()).is_ok());
    }

    #[test]
    fn sink_stub_exists() {
        let _ = Sink::new();
    }

    #[test]
    fn engine_stub_exists() {
        let _ = Engine::new();
    }

    // ── P1043: Pares de independência testcase() para world_types.rs:335 ─────

    #[test]
    fn p1043_route_track_outer_none_id_len_0_isolada() {
        // 335 - C1=T, C2=T: outer.is_some() && id.is_none() && len == 0 -> returns outer directly
        let root = Route::root();
        let child = Route::extend(root.track()).unnested();
        let tr = child.track();
        assert!(check_show_depth(tr).is_ok());
    }

    #[test]
    fn p1043_route_track_outer_with_id_isolada() {
        // 335 - C1=F, C2=T: outer.is_some() && id.is_some() && len == 0 -> Track::track(self)
        let root = Route::root();
        let child = Route::extend(root.track())
            .unnested()
            .with_id(FileId::from_raw(std::num::NonZeroU16::new(42).unwrap()));
        let tr = child.track();
        assert!(check_show_depth(tr).is_ok());
    }

    #[test]
    fn p1043_route_track_outer_with_len_isolada() {
        // 335 - C1=T, C2=F: outer.is_some() && id.is_none() && len > 0 -> Track::track(self)
        let root = Route::root();
        let child = Route::extend(root.track());
        let tr = child.track();
        assert!(check_show_depth(tr).is_ok());
    }
}

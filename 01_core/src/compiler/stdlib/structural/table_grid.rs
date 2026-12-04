//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/structural/table_grid.md
//! @prompt-hash 61d4738f
//! @layer L1
//! @updated 2026-10-17
//!
//! Nativas de tabela e grelha — a estrutura: `table`/`grid` e as suas
//! células, cabeçalhos e rodapés, com os extractores de argumento partilhados.
//!
//! Extraído de `stdlib/structural.rs` no Passo 1014 conforme ADR-0109
//! (atomização — forma B, free function no arquivo da unidade).

use crate::entities::file_id::FileId;
use ecow::EcoString;

use crate::compiler::eval::EvalContext;
use crate::compiler::stdlib::{
    found_diag, key_diag, missing_arg_diag, unexpected_named_diag,
};
use crate::entities::args::Args;
use crate::entities::content::Content;
use crate::entities::source_result::{MessageArg, MessageKey, SourceResult};
use crate::entities::span::Span;
use crate::entities::value::Value;

// ── Sentinelas e construtores de nós estruturais (Passo 69) ─────────────────

use super::table_lines::default_hline_stroke;
use crate::entities::elements::table::{omitted, TableElem};

/// `table(columns?, rows?, ...children)` → `Content::Table`.
///
/// **Primeiro sub-passo Model Fase 2** (ADR-0060). Subset minimal
/// per diagnóstico P157A §3:
/// - `columns: Vec<TrackSizing>` (named); default `[Auto]` (cells
///   numa só coluna).
/// - `rows: Vec<TrackSizing>` (named); default `[Auto]`.
/// - `children: Vec<Content>` (variadic posicional).
///
/// Cells distribuídas via `idx % num_cols` (algoritmo `layout_grid`
/// reusado per ADR-0060 §"Decisão 4"; sem modificação de
/// `grid.rs`).
///
/// **Atributos vanilla scope-out** per ADR-0054 graded e diferidos
/// para passos seguintes:
/// - `gutter`/`column_gutter`/`row_gutter` (refino XS futuro).
/// - `inset`/`align`/`fill`/`stroke` (refino M após Block/Box pattern).
/// - TableCell estruturado (P157B).
/// - TableHeader/Footer (P157C).
/// - TableHLine/VLine (cosmetic — não-foundational).
///
/// Helper `extract_tracks` reusado de `stdlib/layout.rs` (N=2;
/// `pub(super)` per P157A — sibling-module access).
pub fn native_table(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    use crate::compiler::stdlib::layout::{extract_stroke, extract_tracks};
    use crate::entities::layout_types::TrackSizing;

    for key in args.named.keys() {
        // P227 + P228 — accept stroke + fill (paridade native_grid).
        // P459 — accept caption para numeração automática.
        // P459 — `caption` is a crystalline extension kept for numbering.
        if !crate::compiler::stdlib::layout::GRID_PROPERTIES.contains(&key.as_str())
            && key.as_str() != "caption"
        {
            return Err(vec![unexpected_named_diag(
                crate::compiler::stdlib::layout::named_value_span(args, key),
                key,
            )]);
        }
    }
    let value_span = |name: &str| {
        args.occurrences
            .as_ref()
            .and_then(|occurrences| {
                occurrences.iter().rev().find(|arg| arg.name.as_deref() == Some(name))
            })
            .map_or(args.span, |arg| arg.value_span.or(arg.span).or(args.span))
    };
    let mut columns = extract_tracks(args.named.get("columns"), value_span("columns"))?;
    let mut rows = extract_tracks(args.named.get("rows"), value_span("rows"))?;
    // Defaults — `columns`/`rows` omitido cai em `[Auto]` (paridade
    // com Grid em P83).
    if columns.is_empty() {
        columns = vec![TrackSizing::Auto];
    }
    if rows.is_empty() {
        rows = vec![TrackSizing::Auto];
    }
    // Children variádicos posicionais (Content ou Str).
    // P512 — separar linhas hline/vline dos children e calcular row/col
    // efectivos com base na ordem de aparecimento e no número de colunas.
    // P772v — `header`/`footer` extraídos aqui, à parte, mesmo padrão de
    // `native_grid` (P772i): não são argumentos nomeados no vanilla
    // (`table.header(...)`/`table.footer(...)` são elementos-filho
    // posicionais), não incrementam row/col, e só um de cada é suportado
    // (mesmo scope-out de P772i — múltiplos headers por `level` e
    // repeat-across-páginas não implementados).
    let has_headers = args.items.iter().any(|value|
        matches!(value, Value::Content(c) if matches!(c.source_body(), Content::TableHeader(_))));
    let has_lines = args.items.iter().any(|value|
        matches!(value, Value::Content(c) if matches!(c.source_body(), Content::TableHLine(_) | Content::TableVLine(_))));
    let ordered_items = if has_headers && !has_lines {
        Some(
            args.items
                .iter()
                .filter_map(|value| match value {
                    Value::Content(c) => Some(c.clone()),
                    Value::Str(text) => Some(Content::text(text.as_str())),
                    Value::None => Some(Content::Empty),
                    Value::Symbol(symbol) => Some(Content::Symbol(symbol.value.clone())),
                    Value::Length(_)
                    | Value::Color(_)
                    | Value::Bool(_)
                    | Value::Int(_)
                    | Value::Float(_)
                    | Value::Array(_)
                    | Value::Dict(_)
                    | Value::Module(_)
                    | Value::Datetime(_)
                    | Value::Func(_)
                    | Value::LocatedContent(_, _)
                    | Value::Auto
                    | Value::Relative(_)
                    | Value::Ratio(_)
                    | Value::Angle(_)
                    | Value::Stroke(_)
                    | Value::Fraction(_)
                    | Value::Align(_)
                    | Value::Location(_)
                    | Value::Gradient(_)
                    | Value::Regex(_)
                    | Value::Tiling(_)
                    | Value::Bytes(_)
                    | Value::Decimal(_)
                    | Value::Duration(_)
                    | Value::Version(_)
                    | Value::Selector(_)
                    | Value::Args(_)
                    | Value::State(_)
                    | Value::Counter(_)
                    | Value::Label(_)
                    | Value::Dir(_)
                    | Value::Path(_)
                    | Value::Type(_)
                    | Value::SpotColorant(_) => None, // Existing classifier reports the invalid member.
                })
                .collect::<Vec<_>>(),
        )
    } else {
        None
    };
    let mut header: Option<Content> = None;
    let mut footer: Option<Content> = None;
    let mut children: Vec<Content> = Vec::with_capacity(args.items.len());
    let mut hlines: Vec<crate::entities::elements::table_hline::TableHLineElem> =
        Vec::new();
    let mut vlines: Vec<crate::entities::elements::table_vline::TableVLineElem> =
        Vec::new();
    let num_cols = columns.len().max(1);
    let mut row = 0usize;
    let mut col = 0usize;
    for (index, v) in args.items.iter().enumerate() {
        let classified = match v {
            Value::Content(c) => Value::Content(c.source_body().clone()),
            Value::None => Value::Content(Content::Empty),
            Value::Symbol(symbol) => {
                Value::Content(Content::Symbol(symbol.value.clone()))
            }
            other => other.clone(),
        };
        match &classified {
            Value::Content(Content::TableHLine(e)) => {
                let mut h = (**e).clone();
                if h.row == usize::MAX {
                    if h.position == "auto" {
                        h.position = if col == 0 {
                            EcoString::from("top")
                        } else {
                            EcoString::from("bottom")
                        };
                    }
                    h.row = row;
                } else if h.position == "auto" {
                    h.position = EcoString::from("top");
                }
                hlines.push(h);
            }
            Value::Content(Content::TableVLine(e)) => {
                let mut vline = (**e).clone();
                if vline.position == "auto" {
                    vline.position = EcoString::from("start");
                }
                if vline.col == usize::MAX {
                    // Grid lines package — after the latest automatically
                    // placed cell, like the language: a completed row puts
                    // the line at the end border, not back at the start.
                    vline.col = if col == 0 && row > 0 { num_cols } else { col };
                }
                vlines.push(vline);
            }
            // Grid lines package — grid lines are not table lines.
            Value::Content(Content::GridHLine(_)) => {
                return Err(vec![key_diag(
                    v_span(v),
                    MessageKey::GridHlineAsTableLine,
                    vec![],
                )]);
            }
            Value::Content(Content::GridVLine(_)) => {
                return Err(vec![key_diag(
                    v_span(v),
                    MessageKey::GridVlineAsTableLine,
                    vec![],
                )]);
            }
            // ref: lab/typst-original/crates/typst-library/src/layout/grid/mod.rs:486-500
            Value::Content(Content::GridHeader(_)) => {
                return Err(vec![key_diag(
                    v_span(v),
                    MessageKey::GridHeaderAsTableHeader,
                    vec![],
                )]);
            }
            Value::Content(Content::GridFooter(_)) => {
                return Err(vec![key_diag(
                    v_span(v),
                    MessageKey::GridFooterAsTableFooter,
                    vec![],
                )]);
            }
            Value::Content(c @ Content::TableHeader(_)) => {
                if ordered_items.is_some() {
                    continue;
                }
                if let Some(previous) = header.take() {
                    let previous_levels = table_header_levels(&previous);
                    let current_levels = table_header_levels(c);
                    if previous_levels.iter().any(|level| current_levels.contains(level))
                    {
                        return Err(vec![key_diag(
                            Span::detached(),
                            MessageKey::TableHeaderLevelDuplicate,
                            vec![],
                        )]);
                    }
                    let (previous_body, previous_repeat) = match previous {
                        Content::TableHeader(group) => (group.body.clone(), group.repeat),
                        _ => unreachable!("header carrier must remain TableHeader"),
                    };
                    let Content::TableHeader(current) = c else {
                        unreachable!("matched TableHeader above")
                    };
                    header = Some(Content::table_header(
                        Content::sequence(vec![previous_body, current.body.clone()]),
                        previous_repeat && current.repeat,
                    ));
                } else {
                    header = Some(c.clone());
                }
            }
            Value::Content(c @ Content::TableFooter(_)) => {
                if footer.is_some() {
                    return Err(vec![key_diag(
                        Span::detached(),
                        MessageKey::MoreThanOneFooter,
                        vec![],
                    )]);
                }
                footer = Some(c.clone());
            }
            Value::Content(c) => {
                // P822 — paridade vanilla `resolve.rs:1889`: o footer tem
                // de terminar na última linha; qualquer célula do corpo
                // depois do footer é erro (mensagem verbatim). Linhas
                // (hline/vline) depois do footer são aceites (medido no
                // vanilla — sonda P822).
                if footer.is_some() {
                    return Err(vec![key_diag(
                        Span::detached(),
                        MessageKey::FooterMustEndAtLastRow,
                        vec![],
                    )]);
                }
                children.push(if let Value::Content(original) = v {
                    original.clone()
                } else {
                    c.clone()
                });
                col += 1;
                if col >= num_cols {
                    col = 0;
                    row += 1;
                }
            }
            Value::Str(s) => {
                // P822 — mesma validação do braço Content acima.
                if footer.is_some() {
                    return Err(vec![key_diag(
                        Span::detached(),
                        MessageKey::FooterMustEndAtLastRow,
                        vec![],
                    )]);
                }
                children.push(Content::text(s.as_str()));
                col += 1;
                if col >= num_cols {
                    col = 0;
                    row += 1;
                }
            }
            // Every other value is rejected with its span.
            invalid => {
                crate::compiler::stdlib::layout::grid_child(args, index)?;
                debug_assert!(!matches!(invalid, Value::Content(_) | Value::Str(_)));
            }
        }
    }
    // P227 — extract stroke (paridade Grid via extract_stroke shorthand).
    // P726 — `stroke: none` aceite (= sem traço, paridade vanilla).
    // P887 (achado 3 de P885) — omitido ≠ `none` explícito: vanilla dá a
    // `table.stroke` um default de `1pt + black` quando o argumento não é
    // passado (`model/table.rs:268-270`, `#[default(Celled::Value(Sides::
    // splat(Some(Some(Arc::new(Stroke::default()))))))]`, resolvendo via
    // `FixedStroke::default()` em `visualize/stroke.rs:654-665`); só
    // `stroke: none` explícito produz ausência de stroke. `grid()`
    // (`native_grid`, `layout.rs`) não tem este default no vanilla e por
    // isso mantém `Some(Value::None) | None => None` inalterado.
    let stroke = match args.named.get("stroke") {
        Some(Value::None) => None,
        None => Some(default_hline_stroke()),
        // Arrays, functions and sides apply per cell when the table is realized.
        Some(Value::Array(_) | Value::Func(_) | Value::Dict(_)) => None,
        Some(val) => {
            let mut s = extract_stroke(val, "table", "stroke")?;
            match val {
                Value::Length(_) => {
                    s.specified = Default::default();
                    s.specified.thickness = true;
                }
                Value::Color(_) => {
                    s.specified = Default::default();
                    s.specified.paint = true;
                }
                Value::None
                | Value::Bool(_)
                | Value::Int(_)
                | Value::Float(_)
                | Value::Str(_)
                | Value::Array(_)
                | Value::Dict(_)
                | Value::Module(_)
                | Value::Datetime(_)
                | Value::Func(_)
                | Value::Content(_)
                | Value::LocatedContent(_, _)
                | Value::Auto
                | Value::Relative(_)
                | Value::Ratio(_)
                | Value::Angle(_)
                | Value::Stroke(_)
                | Value::Fraction(_)
                | Value::Align(_)
                | Value::Location(_)
                | Value::Gradient(_)
                | Value::Regex(_)
                | Value::Tiling(_)
                | Value::Bytes(_)
                | Value::Decimal(_)
                | Value::Duration(_)
                | Value::Version(_)
                | Value::Selector(_)
                | Value::Symbol(_)
                | Value::Args(_)
                | Value::State(_)
                | Value::Counter(_)
                | Value::Label(_)
                | Value::Dir(_)
                | Value::Path(_)
                | Value::Type(_)
                | Value::SpotColorant(_) => {}
            }
            Some(s)
        }
    };
    // P228 — extract fill (Opção α: apenas Value::Color).
    // P726 — `fill: none` aceite (= sem preenchimento, paridade vanilla).
    let fill = match args.named.get("fill") {
        Some(Value::Color(c)) => Some(c.clone()),
        Some(Value::None | Value::Array(_) | Value::Func(_)) | None => None,
        Some(other) => {
            return Err(vec![found_diag(
                crate::compiler::stdlib::layout::named_value_span(args, "fill"),
                &["color", "gradient", "tiling", "none", "array", "function"],
                other,
            )])
        }
    };
    let align = args
        .named
        .get("align")
        .filter(|value| !matches!(value, Value::Func(_)))
        .map(|value| {
            let span = args
                .occurrences
                .as_ref()
                .and_then(|items| {
                    items.iter().find(|item| item.name.as_deref() == Some("align"))
                })
                .map(|item| item.value_span)
                .unwrap_or(args.span);
            table_alignment(value, span)
        })
        .transpose()?;
    // P1050 — extract inset (default: Sides::uniform(5pt) paridade vanilla table).
    let inset: crate::entities::sides::Sides<crate::entities::layout_types::Length> =
        match args.named.get("inset") {
            Some(Value::Length(l)) => crate::entities::sides::Sides::uniform(*l),
            Some(Value::None) => crate::entities::sides::Sides::uniform(
                crate::entities::layout_types::Length::pt(0.0),
            ),
            None => crate::entities::sides::Sides::uniform(
                crate::entities::layout_types::Length::pt(5.0),
            ),
            Some(Value::Array(_) | Value::Func(_)) => {
                crate::entities::sides::Sides::uniform(
                    crate::entities::layout_types::Length::pt(5.0),
                )
            }
            Some(other) => {
                let sides =
                    crate::entities::elements::table_cell::TableCellProperties::style_inset(
                        other,
                    )
                    .ok_or_else(|| {
                        vec![found_diag(
                            crate::compiler::stdlib::layout::named_value_span(args, "inset"),
                            &["relative length", "dictionary", "array", "function", "none"],
                            other,
                        )]
                    })?;
                let five = crate::entities::layout_types::Length::pt(5.0);
                crate::entities::sides::Sides::new(
                    sides.left.unwrap_or(five),
                    sides.top.unwrap_or(five),
                    sides.right.unwrap_or(five),
                    sides.bottom.unwrap_or(five),
                )
            }
        };
    // P459 — caption opcional (Content ou Str); None se omitido.
    let caption = match args.named.get("caption") {
        Some(Value::Content(c)) => Some(c.clone()),
        Some(Value::Str(s)) => Some(Content::text(s.as_str())),
        Some(Value::None) | None => None,
        Some(other) => {
            return Err(vec![found_diag(Span::detached(), &["content"], other)])
        }
    };
    let ordered = ordered_items.is_some();
    Ok(Value::Content(Content::Table(std::sync::Arc::new(
        crate::entities::elements::table::TableElem {
            items: ordered_items,
            source_span: args.span,
            resolved: None,
            rows_explicit: args.named.contains_key("rows"),
            columns,
            rows,
            children: if ordered { Vec::new() } else { children },
            hlines: if ordered { Vec::new() } else { hlines },
            vlines: if ordered { Vec::new() } else { vlines },
            header: if ordered { None } else { header },
            footer: if ordered { None } else { footer },
            stroke,
            fill,
            caption,
            summary: None,
            inset,
            align,
            omitted: TABLE_PROPERTIES
                .iter()
                .filter(|(name, _)| !args.named.contains_key(*name))
                .fold(omitted::NATIVE, |bits, (_, bit)| bits | bit),
            spec: Some(std::sync::Arc::new(crate::compiler::stdlib::layout::grid_spec(
                args,
            )?)),
        },
    ))))
}

const TABLE_PROPERTIES: &[(&str, u32)] = &[
    ("columns", omitted::COLUMNS),
    ("rows", omitted::ROWS),
    ("fill", omitted::FILL),
    ("stroke", omitted::STROKE),
    ("inset", omitted::INSET),
];

/// Valor a transportar por `#set table`, ou `None` se ainda não tem efeito.
pub(in crate::compiler) fn declare_table(
    name: &str,
    value: &Value,
    inherited: Option<&Value>,
) -> Option<Value> {
    use crate::compiler::stdlib::layout::{
        declare_sides, declare_stroke, extract_tracks,
    };
    match name {
        "columns" | "rows" => extract_tracks(Some(value), Span::detached())
            .ok()
            .map(|_| value.clone()),
        "fill" => matches!(value, Value::Color(_) | Value::None).then(|| value.clone()),
        "stroke" => declare_stroke(value, inherited, "table"),
        "inset" => declare_sides(value, inherited),
        _ => None,
    }
}

/// Sobrepõe a uma cadeia capturada as declarações do ponto de inserção.
pub(in crate::compiler) fn insert_table_declarations(
    captured: &crate::entities::style_chain::StyleChain,
    insertion: &crate::entities::style_chain::StyleChain,
) -> crate::entities::style_chain::StyleChain {
    let mut out = captured.clone();
    for (name, _) in TABLE_PROPERTIES {
        let key = format!("table.{name}");
        if let Some(value) = insertion.custom(&key) {
            if out.custom(&key) != Some(value) {
                out = out.push_custom(key, value.clone());
            }
        }
    }
    out
}

/// Preenche as propriedades omitidas com as declaradas na cadeia.
pub(in crate::compiler) fn declared_table(
    e: &TableElem,
    chain: &crate::entities::style_chain::StyleChain,
) -> TableElem {
    use crate::compiler::stdlib::layout::extract_tracks;
    use crate::entities::elements::table_cell::TableCellProperties;
    use crate::entities::layout_types::TrackSizing;
    let mut out = e.clone();
    let declared = |name: &str| chain.custom(&format!("table.{name}"));
    let tracks = |name: &str| {
        let mut tracks = extract_tracks(declared(name), e.source_span).ok()?;
        if tracks.is_empty() {
            tracks = vec![TrackSizing::Auto];
        }
        declared(name).map(|_| tracks)
    };
    if e.omitted & omitted::COLUMNS != 0 {
        if let Some(columns) = tracks("columns") {
            let count = columns.len();
            out.columns = columns;
            // Com colunas omitidas a linha foi contada numa só coluna.
            for line in &mut out.hlines {
                if line.row % count != 0 && line.position == "top" {
                    line.position = "bottom".into();
                }
                line.row /= count;
            }
        }
    }
    if e.omitted & omitted::ROWS != 0 {
        if let Some(rows) = tracks("rows") {
            out.rows = rows;
            out.rows_explicit = true;
        }
    }
    if e.omitted & omitted::FILL != 0 {
        if let Some(Value::Color(color)) = declared("fill") {
            out.fill = Some(color.clone());
        }
    }
    let omitted_stroke = e.omitted & omitted::STROKE != 0;
    if let Some(Value::Stroke(base)) = declared("stroke") {
        if omitted_stroke {
            out.stroke = Some(TableCellProperties::fold_stroke(
                base,
                Some(&default_hline_stroke()),
            ));
        } else if let (Some(stroke), true) = (&e.stroke, e.omitted & omitted::NATIVE != 0)
        {
            out.stroke = Some(TableCellProperties::fold_stroke(stroke, Some(base)));
        }
    } else if omitted_stroke && matches!(declared("stroke"), Some(Value::None)) {
        out.stroke = None;
    }
    if e.omitted & omitted::INSET != 0 {
        if let Some(sides) = declared("inset").and_then(TableCellProperties::style_inset)
        {
            out.inset = crate::entities::sides::Sides::new(
                sides.left.unwrap_or(e.inset.left),
                sides.top.unwrap_or(e.inset.top),
                sides.right.unwrap_or(e.inset.right),
                sides.bottom.unwrap_or(e.inset.bottom),
            );
        }
    }
    out
}

// ── Passo 157B (ADR-0060 Fase 2 sub-passo 2) — table cell ───────────────────

/// Coage `Value` para `Option<usize>` per ADR-0064 Caso A.
///
/// `Value::Auto` ou `Value::None` → `None` (None ↔ Auto vanilla).
/// `Value::Int(n)` com `n >= min as i64` → `Some(n as usize)`.
/// Outros tipos ou `n < min` → erro hard com diagnóstico claro.
///
/// Helper privado P157B; param `min` permite reuso para `x`/`y`
/// (min=0; auto-placement) e `colspan`/`rowspan` (min=1; paridade
/// vanilla `NonZeroUsize`).
fn extract_usize_or_none_min(
    val: &Value,
    _fn_name: &str,
    _field: &str,
    min: usize,
) -> SourceResult<Option<usize>> {
    match val {
        Value::Auto => Ok(None),
        Value::None => Ok(None),
        Value::Int(n) => {
            if *n < min as i64 {
                Err(vec![key_diag(
                    Span::detached(),
                    if min == 0 {
                        MessageKey::NumberMustBeAtLeastZero
                    } else {
                        MessageKey::NumberMustBePositive
                    },
                    vec![],
                )])
            } else {
                Ok(Some(*n as usize))
            }
        }
        other => Err(vec![found_diag(Span::detached(), &["integer", "auto"], other)]),
    }
}

/// P235 — extrai Align2D de Value individual (Align directo, ou Str
/// parsed via Align2D::from_string). Helper privado paralelo a
/// `extract_alignment(args)` em stdlib/layout.rs mas aceita `&Value`
/// (named arg single value).
fn extract_align_value(
    val: &Value,
    _fn_name: &str,
    _field: &str,
) -> SourceResult<crate::entities::layout_types::Align2D> {
    match val {
        Value::Align(a) => Ok(*a),
        Value::Str(s) => {
            Ok(crate::entities::layout_types::Align2D::from_string(s.as_str()))
        }
        other => Err(vec![found_diag(Span::detached(), &["alignment", "auto"], other)]),
    }
}

/// P235 — extrai `Sides<Length>` de Value individual. Aceita `Length`
/// uniforme (paridade P156H Block.inset usage). Parsing complexo
/// (sides explícitos por axis) candidato refino futuro.
fn extract_inset_value(
    val: &Value,
    _fn_name: &str,
    _field: &str,
) -> SourceResult<crate::entities::sides::Sides<crate::entities::layout_types::Length>> {
    use crate::entities::layout_types::Length;
    use crate::entities::sides::Sides;
    match val {
        Value::Length(l) => Ok(Sides::uniform(*l)),
        Value::Float(f) => Ok(Sides::uniform(Length::pt(*f))),
        Value::Int(n) => Ok(Sides::uniform(Length::pt(*n as f64))),
        Value::Relative(_) | Value::Ratio(_) => Ok(Sides::uniform(
            crate::compiler::stdlib::layout::extract_length(val).unwrap_or(Length::ZERO),
        )),
        Value::Dict(_) if crate::entities::elements::table_cell::TableCellProperties::style_inset(val).is_some() => {
            let sides =
                crate::entities::elements::table_cell::TableCellProperties::style_inset(val)
                    .unwrap_or_else(|| Sides::uniform(None));
            Ok(Sides::new(
                sides.left.unwrap_or(Length::ZERO),
                sides.top.unwrap_or(Length::ZERO),
                sides.right.unwrap_or(Length::ZERO),
                sides.bottom.unwrap_or(Length::ZERO),
            ))
        }
        other => Err(vec![key_diag(
            Span::detached(),
            MessageKey::UniformLengthExpected,
            vec![MessageArg::Type(
                crate::compiler::eval::operators::error_formatting::vanilla_type_name(
                    other,
                )
                .to_string(),
            )],
        )]),
    }
}

/// Constrói a célula lexical, preservando presença de campos explícitos.
/// Posições/estilos herdados e padding permanecem com os owners de realização.
/// X/y aceitam inteiro não negativo ou auto; spans exigem inteiro positivo.
/// Auto e none explícitos não são confundidos com omissão.
pub fn native_table_cell(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    let body = match args.items.first() {
        Some(Value::Content(c)) => c.clone(),
        Some(Value::Str(s)) => Content::text(s.as_str()),
        Some(other) => {
            return Err(vec![found_diag(Span::detached(), &["content"], other)])
        }
        None => return Err(vec![missing_arg_diag(Span::detached(), "body")]),
    };

    let mut x: Option<usize> = None;
    let mut y: Option<usize> = None;
    let mut colspan: Option<usize> = None;
    let mut rowspan: Option<usize> = None;

    let mut stroke: Option<crate::entities::geometry::Stroke> = None;
    // Grid lines package — a sides dictionary is the cell own per-side stroke.
    let mut side_strokes: Option<
        std::sync::Arc<crate::entities::elements::table_cell::CellStrokes>,
    > = None;
    let mut fill: Option<crate::entities::layout_types::Color> = None;
    // P235 — 3 named args algorítmicos paralelo GridCell.
    let mut align: Option<crate::entities::layout_types::Align2D> = None;
    let mut inset: Option<
        crate::entities::sides::Sides<crate::entities::layout_types::Length>,
    > = None;
    let mut breakable: Option<bool> = None;
    use crate::entities::elements::table_cell::{CellFieldPresence, TableCellPresence};
    let mut presence = TableCellPresence::default();
    for (key, value) in args.named.iter() {
        let span = args
            .occurrences
            .as_ref()
            .and_then(|items| {
                items
                    .iter()
                    .rev()
                    .find(|item| item.name.as_deref() == Some(key.as_str()))
            })
            .map(|item| item.value_span)
            .unwrap_or(args.span);
        let expected = |types: &[&str]| vec![found_diag(span, types, value)];
        let state = if matches!(value, Value::Auto) {
            CellFieldPresence::Auto
        } else {
            CellFieldPresence::Explicit
        };
        match key.as_str() {
            "x" | "y" | "colspan" | "rowspan" => {
                let smart = matches!(key.as_str(), "x" | "y");
                let cast = match value {
                    Value::Auto if smart => None,
                    Value::Int(n) if *n >= if smart { 0 } else { 1 } => Some(*n as usize),
                    Value::Int(_) => {
                        return Err(vec![key_diag(
                            span,
                            if smart {
                                MessageKey::NumberMustBeAtLeastZero
                            } else {
                                MessageKey::NumberMustBePositive
                            },
                            vec![],
                        )])
                    }
                    _ => {
                        return Err(expected(if smart {
                            &["integer", "auto"][..]
                        } else {
                            &["integer"][..]
                        }))
                    }
                };
                match key.as_str() {
                    "x" => {
                        x = cast;
                        presence.x = state;
                    }
                    "y" => {
                        y = cast;
                        presence.y = state;
                    }
                    "colspan" => {
                        colspan = cast;
                        presence.colspan = true;
                    }
                    "rowspan" => {
                        rowspan = cast;
                        presence.rowspan = true;
                    }
                    _ => unreachable!("validated position field"),
                }
            }
            "stroke" => {
                presence.stroke = true;
                if let Some(sides) =
                    crate::compiler::stdlib::layout::stroke_sides(value, "table_cell")
                        .map_err(|mut errors| {
                            for error in &mut errors {
                                error.span = span;
                            }
                            errors
                        })?
                {
                    side_strokes = Some(std::sync::Arc::new(
                        crate::entities::elements::table_cell::CellStrokes {
                            own: Some(sides),
                            grid: None,
                        },
                    ));
                    stroke = None;
                    continue;
                }
                stroke = if matches!(value, Value::None) {
                    None
                } else {
                    if matches!(value, Value::Auto) {
                        return Err(expected(&[
                            "length",
                            "color",
                            "gradient",
                            "tiling",
                            "dictionary",
                            "stroke",
                            "none",
                        ]));
                    }
                    let mut parsed = crate::compiler::stdlib::layout::extract_stroke(
                        value,
                        "table_cell",
                        "stroke",
                    )
                    .map_err(|mut errors| {
                        for error in &mut errors {
                            error.span = span;
                        }
                        errors
                    })?;
                    match value {
                        Value::Length(_) => parsed.specified.thickness = true,
                        Value::Color(_) => parsed.specified.paint = true,
                        Value::None
                        | Value::Bool(_)
                        | Value::Int(_)
                        | Value::Float(_)
                        | Value::Str(_)
                        | Value::Array(_)
                        | Value::Dict(_)
                        | Value::Module(_)
                        | Value::Datetime(_)
                        | Value::Func(_)
                        | Value::Content(_)
                        | Value::LocatedContent(_, _)
                        | Value::Auto
                        | Value::Relative(_)
                        | Value::Ratio(_)
                        | Value::Angle(_)
                        | Value::Stroke(_)
                        | Value::Fraction(_)
                        | Value::Align(_)
                        | Value::Location(_)
                        | Value::Gradient(_)
                        | Value::Regex(_)
                        | Value::Tiling(_)
                        | Value::Bytes(_)
                        | Value::Decimal(_)
                        | Value::Duration(_)
                        | Value::Version(_)
                        | Value::Selector(_)
                        | Value::Symbol(_)
                        | Value::Args(_)
                        | Value::State(_)
                        | Value::Counter(_)
                        | Value::Label(_)
                        | Value::Dir(_)
                        | Value::Path(_)
                        | Value::Type(_)
                        | Value::SpotColorant(_) => {}
                    }
                    Some(parsed)
                };
            }
            "fill" => {
                presence.fill = state;
                fill = match value {
                    Value::Auto | Value::None => None,
                    Value::Color(c) => Some(c.clone()),
                    _ => {
                        return Err(expected(&[
                            "color", "gradient", "tiling", "none", "auto",
                        ]))
                    }
                };
            }
            "align" => {
                presence.align = state;
                align = match value {
                    Value::Auto => None,
                    Value::None => return Err(expected(&["alignment", "auto"])),
                    Value::Bool(_)
                    | Value::Int(_)
                    | Value::Float(_)
                    | Value::Str(_)
                    | Value::Array(_)
                    | Value::Dict(_)
                    | Value::Module(_)
                    | Value::Datetime(_)
                    | Value::Func(_)
                    | Value::Content(_)
                    | Value::LocatedContent(_, _)
                    | Value::Length(_)
                    | Value::Relative(_)
                    | Value::Ratio(_)
                    | Value::Angle(_)
                    | Value::Color(_)
                    | Value::Stroke(_)
                    | Value::Fraction(_)
                    | Value::Align(_)
                    | Value::Location(_)
                    | Value::Gradient(_)
                    | Value::Regex(_)
                    | Value::Tiling(_)
                    | Value::Bytes(_)
                    | Value::Decimal(_)
                    | Value::Duration(_)
                    | Value::Version(_)
                    | Value::Selector(_)
                    | Value::Symbol(_)
                    | Value::Args(_)
                    | Value::State(_)
                    | Value::Counter(_)
                    | Value::Label(_)
                    | Value::Dir(_)
                    | Value::Path(_)
                    | Value::Type(_)
                    | Value::SpotColorant(_) => {
                        Some(extract_align_value(value, "table_cell", "align").map_err(
                            |mut errors| {
                                for error in &mut errors {
                                    error.span = span;
                                }
                                errors
                            },
                        )?)
                    }
                };
            }
            "inset" => {
                presence.inset = state;
                inset = match value {
                    Value::Auto => None,
                    Value::None => {
                        return Err(expected(&["relative length", "dictionary", "auto"]))
                    }
                    Value::Bool(_)
                    | Value::Int(_)
                    | Value::Float(_)
                    | Value::Str(_)
                    | Value::Array(_)
                    | Value::Dict(_)
                    | Value::Module(_)
                    | Value::Datetime(_)
                    | Value::Func(_)
                    | Value::Content(_)
                    | Value::LocatedContent(_, _)
                    | Value::Length(_)
                    | Value::Relative(_)
                    | Value::Ratio(_)
                    | Value::Angle(_)
                    | Value::Color(_)
                    | Value::Stroke(_)
                    | Value::Fraction(_)
                    | Value::Align(_)
                    | Value::Location(_)
                    | Value::Gradient(_)
                    | Value::Regex(_)
                    | Value::Tiling(_)
                    | Value::Bytes(_)
                    | Value::Decimal(_)
                    | Value::Duration(_)
                    | Value::Version(_)
                    | Value::Selector(_)
                    | Value::Symbol(_)
                    | Value::Args(_)
                    | Value::State(_)
                    | Value::Counter(_)
                    | Value::Label(_)
                    | Value::Dir(_)
                    | Value::Path(_)
                    | Value::Type(_)
                    | Value::SpotColorant(_) => {
                        Some(extract_inset_value(value, "table_cell", "inset").map_err(
                            |_| expected(&["relative length", "dictionary", "auto"]),
                        )?)
                    }
                };
            }
            "breakable" => {
                presence.breakable = state;
                breakable = match value {
                    Value::Auto => None,
                    Value::Bool(b) => Some(*b),
                    _ => return Err(expected(&["boolean", "auto"])),
                };
            }
            other => return Err(vec![unexpected_named_diag(span, other)]),
        }
    }

    Ok(Value::Content(Content::TableCell(std::sync::Arc::new(
        crate::entities::elements::table_cell::TableCellElem {
            source_span: args.span,
            resolved: None,
            standalone: None,
            presence,
            body,
            x,
            y,
            colspan,
            rowspan,
            stroke,
            side_strokes,
            fill,
            align,
            inset,
            breakable,
            kind: crate::entities::elements::table_cell::TableCellKind::Auto,
        },
    ))))
}

// ── Passo 157C (ADR-0060 Fase 2 sub-passo 3 — fecha table foundations) ─────

/// Coage `Value` para `bool` com default arbitrário per ADR-0064
/// Caso D (vanilla `bool` com default não-`false`; cristalino
/// usa `bool` directo com documentação explícita do default).
///
/// `Value::Bool(b)` → `b`.
/// `Value::None` ou ausência → `default`.
/// Outros tipos → erro hard com diagnóstico claro.
///
/// Helper privado P157C; param `default` permite reuso para
/// `repeat` (default true) e futuros bool fields com defaults
/// arbitrários (e.g. P158 figure-kinds).
///
/// Distinção vs `extract_weak` (em `stdlib/layout.rs`): este
/// helper é genérico no `field` e no `default`, enquanto
/// `extract_weak` é específico para key="weak" default=false.
/// Helpers separados preservam separação de domínios per
/// ADR-0037.
fn extract_bool_with_default(
    args: &Args,
    _fn_name: &str,
    _field: &str,
    default: bool,
) -> SourceResult<bool> {
    match args.named.get(_field) {
        Some(Value::Bool(b)) => Ok(*b),
        Some(Value::None) => Ok(default),
        Some(other) => Err(vec![found_diag(Span::detached(), &["boolean"], other)]),
        None => Ok(default),
    }
}

/// `table_header(body, repeat: true)` → `Content::TableHeader`.
///
/// **Terceiro e último sub-passo Model Fase 2** (ADR-0060 §"Decisão 1"
/// sub-passo 3 — fecha "table foundations" declarado).
/// Par simétrico com `native_table_footer`.
///
/// **Naming `table_header` flat** (não vanilla `table.header`)
/// per padrão P157B — FieldAccess actual cristalino não suporta
/// namespacing de funcs.
///
/// **Atributos**:
/// - `body` posicional obrigatório (Content ou Str).
/// - `repeat: bool` (named); ADR-0064 Caso D; default `true`
///   (paridade vanilla — divergência intencional do default Rust
///   `bool::default() == false`).
///
/// **Atributos vanilla scope-out** per ADR-0054 graded:
/// - `level: NonZeroU32` (hierarquia Header) — refino futuro.
/// - `repeat-rows: Smart<usize>` — refino futuro.
/// - Children variádicos estruturados (`Vec<TableItem>`) —
///   divergência aceite per ADR-0033 (cristalino usa `body`).
///
/// **Limitação per ADR-0054 graded**: `repeat` armazenado mas
/// **ignorado em layout** — algoritmo de repetição em page breaks
/// diferido em **DEBT-56** (refactor multi-region).
pub fn native_table_header(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    // P772i — colectar todos os argumentos posicionais, não só o primeiro
    // (mesmo bug de `native_grid_header`, ver comentário lá).
    let level = header_level(args)?;
    let mut cell_values: Vec<Content> = Vec::with_capacity(args.items.len());
    for v in args.items.iter() {
        reject_nested_group(v)?;
        let content = match v {
            Value::Content(c) => c.clone(),
            Value::Str(s) => Content::text(s.as_str()),
            other => return Err(vec![found_diag(Span::detached(), &["content"], other)]),
        };
        let origin = content.source_span();
        let source_wrapped = matches!(&content, Content::Source(_));
        let mut cell = match content.source_body() {
            Content::TableCell(cell) => cell.as_ref().clone(),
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
            | Content::Symbol(_)
            | Content::MathIdent(_)
            | Content::MathText(_)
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
            | Content::Styled(_)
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
            | Content::Dynamic(_) => {
                crate::entities::elements::table_cell::TableCellElem {
                    source_span: if origin.is_detached() { args.span } else { origin },
                    resolved: None,
                    standalone: None,
                    presence: Default::default(),
                    body: content.clone(),
                    x: None,
                    y: None,
                    colspan: None,
                    rowspan: None,
                    stroke: None,
                    side_strokes: None,
                    fill: None,
                    align: None,
                    inset: None,
                    breakable: None,
                    kind: crate::entities::elements::table_cell::TableCellKind::Auto,
                }
            }
        };
        if cell.source_span.is_detached() && !origin.is_detached() {
            cell.source_span = origin;
        }
        use crate::entities::elements::table_cell::TableCellKind;
        cell.kind = match cell.kind {
            TableCellKind::Auto => TableCellKind::Header {
                level,
                scope: crate::entities::elements::table_cell::TableHeaderScope::Column,
            },
            TableCellKind::Header { .. } | TableCellKind::Data => cell.kind,
        };
        let product = Content::TableCell(std::sync::Arc::new(cell));
        let product = if source_wrapped {
            Content::Source(std::sync::Arc::new(
                crate::entities::content::SourceContent { body: product, span: origin },
            ))
        } else {
            product
        };
        cell_values.push(product);
    }
    let body = Content::sequence(cell_values);

    for key in args.named.keys() {
        if !["repeat", "level"].contains(&key.as_str()) {
            return Err(vec![unexpected_named_diag(Span::detached(), key)]);
        }
    }

    let repeat = extract_bool_with_default(args, "table_header", "repeat", true)?;

    let mut content = Content::table_header(body, repeat);
    let Content::TableHeader(header) = &mut content else { unreachable!() };
    std::sync::Arc::make_mut(header).level = level;
    Ok(Value::Content(content))
}

/// `level` of a grid or table header: a positive integer, default 1.
fn v_span(value: &Value) -> Span {
    if let Value::Content(content) = value {
        content.source_span()
    } else {
        Span::detached()
    }
}

fn header_level(args: &Args) -> SourceResult<u32> {
    Ok(match args.named.get("level") {
        None => 1,
        Some(Value::Int(value)) => {
            if *value > 0 && *value <= u32::MAX as i64 {
                *value as u32
            } else {
                return Err(vec![key_diag(
                    Span::detached(),
                    MessageKey::NumberMustBePositive,
                    vec![],
                )]);
            }
        }
        Some(other) => {
            return Err(vec![found_diag(Span::detached(), &["integer"], other)])
        }
    })
}

/// ref: lab/typst-original/crates/typst-library/src/layout/grid/mod.rs:530-545
/// A header or footer cannot hold another header or footer.
fn reject_nested_group(value: &Value) -> SourceResult<()> {
    let Value::Content(content) = value else { return Ok(()) };
    let key = if let Content::GridHeader(_) = content.source_body() {
        MessageKey::GridHeaderInGroup
    } else if let Content::TableHeader(_) = content.source_body() {
        MessageKey::TableHeaderInGroup
    } else if let Content::GridFooter(_) = content.source_body() {
        MessageKey::GridFooterInGroup
    } else if let Content::TableFooter(_) = content.source_body() {
        MessageKey::TableFooterInGroup
    } else {
        return Ok(());
    };
    Err(vec![key_diag(content.source_span(), key, vec![])])
}

fn table_header_levels(content: &Content) -> std::collections::BTreeSet<u32> {
    fn collect(content: &Content, levels: &mut std::collections::BTreeSet<u32>) {
        match content.source_body() {
            Content::TableHeader(header) => collect(&header.body, levels),
            Content::Sequence(items) => {
                for item in items.iter() {
                    collect(item, levels);
                }
            }
            Content::TableCell(cell) => {
                use crate::entities::elements::table_cell::TableCellKind;
                match cell.kind {
                    TableCellKind::Header { level, .. } => {
                        levels.insert(level);
                    }
                    TableCellKind::Auto | TableCellKind::Data => {}
                }
            }
            Content::Source(_)
            | Content::ShowRecipe(_)
            | Content::Realized(_)
            | Content::Located(_)
            | Content::Empty
            | Content::Text(_)
            | Content::Space
            | Content::SpaceFromNewline
            | Content::Parbreak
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
            | Content::Symbol(_)
            | Content::MathIdent(_)
            | Content::MathText(_)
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
            | Content::Styled(_)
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
            | Content::Bibliography(_)
            | Content::Cite(_)
            | Content::Footnote(_)
            | Content::FootnoteEntry(_)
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
            | Content::Dynamic(_) => {
                levels.insert(1);
            }
        }
    }

    let mut levels = std::collections::BTreeSet::new();
    collect(content, &mut levels);
    levels
}

/// `table_footer(body, repeat: true)` → `Content::TableFooter`.
///
/// Converte cada argumento em uma célula crua; preserva Cell explícita e
/// sua origem. Ao contrário do header, não promove o kind Auto.
pub fn native_table_footer(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    // P772i — colectar todos os argumentos posicionais, não só o primeiro
    // (mesmo bug de `native_grid_header`, ver comentário lá).
    let mut cell_values: Vec<Content> = Vec::with_capacity(args.items.len());
    for v in args.items.iter() {
        reject_nested_group(v)?;
        let content = match v {
            Value::Content(c) => c.clone(),
            Value::Str(s) => Content::text(s.as_str()),
            other => return Err(vec![found_diag(Span::detached(), &["content"], other)]),
        };
        let origin = content.source_span();
        let source_wrapped = matches!(&content, Content::Source(_));
        if matches!(content.source_body(), Content::TableCell(_)) {
            cell_values.push(content);
        } else {
            let Content::TableCell(mut cell) =
                Content::table_cell(content, None, None, None, None)
            else {
                unreachable!()
            };
            std::sync::Arc::make_mut(&mut cell).source_span =
                if origin.is_detached() { args.span } else { origin };
            let product = Content::TableCell(cell);
            let product = if source_wrapped {
                Content::Source(std::sync::Arc::new(
                    crate::entities::content::SourceContent {
                        body: product,
                        span: origin,
                    },
                ))
            } else {
                product
            };
            cell_values.push(product);
        }
    }
    let body = Content::sequence(cell_values);

    for key in args.named.keys() {
        if !["repeat"].contains(&key.as_str()) {
            return Err(vec![unexpected_named_diag(Span::detached(), key)]);
        }
    }

    let repeat = extract_bool_with_default(args, "table_footer", "repeat", true)?;

    Ok(Value::Content(Content::table_footer(body, repeat)))
}

// ── Passo 224 (ADR-0061 Fase 4 candidata sub-3) — grid_cell + grid_header + grid_footer ──

/// `grid_cell(body, x?, y?, colspan?, rowspan?)` → `Content::GridCell`.
///
/// **P224.C — primeira aplicação de placement algorítmico real**
/// (fecha DEBT-34e via módulo `grid_placement.rs`).
///
/// Implementação idêntica linha-a-linha a `native_table_cell` (P157B) —
/// 5 fields paridade. `x`/`y`/`colspan`/`rowspan` agora **resolvidos
/// pelo Grid layouter** (não-ignorados; DEBT-34e fechada).
///
/// Atributos vanilla scope-out per ADR-0054 graded: `align`/`fill`/
/// `stroke`/`inset`/`breakable` per-cell — refinos futuros candidatos
/// NÃO-reservados.
pub fn native_grid_cell(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    let body = match args.items.first() {
        Some(Value::Content(c)) => c.clone(),
        Some(Value::Str(s)) => Content::text(s.as_str()),
        Some(other) => {
            return Err(vec![found_diag(Span::detached(), &["content"], other)])
        }
        None => return Err(vec![missing_arg_diag(Span::detached(), "body")]),
    };

    let mut x: Option<usize> = None;
    let mut y: Option<usize> = None;
    let mut colspan: Option<usize> = None;
    let mut rowspan: Option<usize> = None;
    let mut stroke: Option<crate::entities::geometry::Stroke> = None;
    // Grid lines package — a sides dictionary is the cell own per-side stroke.
    let mut side_strokes: Option<
        std::sync::Arc<crate::entities::elements::table_cell::CellStrokes>,
    > = None;
    let mut fill: Option<crate::entities::layout_types::Color> = None;
    // P235 — 3 named args algorítmicos.
    let mut align: Option<crate::entities::layout_types::Align2D> = None;
    let mut inset: Option<
        crate::entities::sides::Sides<crate::entities::layout_types::Length>,
    > = None;
    let mut breakable: Option<bool> = None;

    for (key, value) in args.named.iter() {
        match key.as_str() {
            "x" => x = extract_usize_or_none_min(value, "grid_cell", "x", 0)?,
            "y" => y = extract_usize_or_none_min(value, "grid_cell", "y", 0)?,
            "colspan" => {
                colspan = extract_usize_or_none_min(value, "grid_cell", "colspan", 1)?
            }
            "rowspan" => {
                rowspan = extract_usize_or_none_min(value, "grid_cell", "rowspan", 1)?
            }
            // P230 — stroke/fill per-cell (override Grid-level via .or()).
            // Reuso `extract_stroke` helper P227 (N=1 → 2 cumulativo).
            // P726 — `stroke: none` / `fill: none` aceites (= omitido, paridade vanilla).
            "stroke" => {
                if let Some(sides) =
                    crate::compiler::stdlib::layout::stroke_sides(value, "grid_cell")?
                {
                    side_strokes = Some(std::sync::Arc::new(
                        crate::entities::elements::table_cell::CellStrokes {
                            own: Some(sides),
                            grid: None,
                        },
                    ));
                    stroke = None;
                } else if matches!(value, Value::None) {
                    // Grid lines package — `none` removes every side of the cell.
                    side_strokes = Some(std::sync::Arc::new(
                        crate::entities::elements::table_cell::CellStrokes {
                            own: Some(crate::entities::sides::Sides::new(
                                Some(None),
                                Some(None),
                                Some(None),
                                Some(None),
                            )),
                            grid: None,
                        },
                    ));
                    stroke = None;
                } else {
                    // Grid lines package — keep which fields were given, so
                    // that the stroke folds like the language.
                    stroke = Some(crate::compiler::stdlib::layout::specified_stroke(
                        value,
                        "grid_cell",
                    )?);
                }
            }
            "fill" => match value {
                Value::Color(c) => fill = Some(c.clone()),
                Value::None | Value::Auto => fill = None,
                other => {
                    return Err(vec![found_diag(
                        Span::detached(),
                        &["color", "gradient", "tiling", "none", "auto"],
                        other,
                    )])
                }
            },
            // P235 — align/inset/breakable per-cell (override Grid-level
            // via .or() resolution; pattern N=2 → 3 cumulativo atinge
            // limiar formalização).
            "align" if matches!(value, Value::Auto) => align = None,
            "align" => align = Some(extract_align_value(value, "grid_cell", "align")?),
            "inset" if matches!(value, Value::Auto) => inset = None,
            "inset" => inset = Some(extract_inset_value(value, "grid_cell", "inset")?),
            "breakable" => match value {
                Value::Bool(b) => breakable = Some(*b),
                Value::Auto => breakable = None,
                other => {
                    return Err(vec![found_diag(
                        Span::detached(),
                        &["boolean", "auto"],
                        other,
                    )])
                }
            },
            other => return Err(vec![unexpected_named_diag(Span::detached(), other)]),
        }
    }

    Ok(Value::Content(Content::GridCell(std::sync::Arc::new(
        crate::entities::elements::grid_cell::GridCellElem {
            body,
            x,
            y,
            colspan,
            rowspan,
            stroke,
            side_strokes,
            fill,
            align,
            inset,
            breakable,
        },
    ))))
}

/// `grid_header(body, repeat: true)` → `Content::GridHeader`.
///
/// **P224.B** — paridade absoluta com `native_table_header` (P157C);
/// implementação literal excepto naming `table_header → grid_header` +
/// variant `TableHeader → GridHeader`.
///
/// `repeat: bool` ADR-0064 Caso D; default `true` (paridade vanilla).
/// Semantic real de repetição em page breaks adiada per ADR-0054 graded
/// (paridade P157C; pattern N=5 cumulativo "Field armazenado semantic
/// adiada" P156D/E/G/P223/P224).
pub fn native_grid_header(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    // P772i — colectar TODOS os argumentos posicionais (`grid.header[A][B]`
    // = múltiplas células, sintaxe de vários blocos de conteúdo trailing),
    // não só o primeiro. `args.items.first()` descartava silenciosamente
    // todas as células a partir da segunda — confirmado por repro directo
    // (`grid.header[Nome][Idade]` só renderizava "Nome"). Ver
    // lab/results/construction/diagnostics/paridade-producao-p772i.md.
    let mut cell_values: Vec<Content> = Vec::with_capacity(args.items.len());
    for v in args.items.iter() {
        reject_nested_group(v)?;
        let classified = match v {
            Value::Content(c) => Value::Content(c.source_body().clone()),
            other => other.clone(),
        };
        match &classified {
            Value::Content(c) => cell_values.push(c.clone()),
            Value::Str(s) => cell_values.push(Content::text(s.as_str())),
            other => return Err(vec![found_diag(Span::detached(), &["content"], other)]),
        }
    }
    let body = Content::sequence(cell_values);

    for key in args.named.keys() {
        if !["repeat", "level"].contains(&key.as_str()) {
            return Err(vec![unexpected_named_diag(Span::detached(), key)]);
        }
    }

    let repeat = extract_bool_with_default(args, "grid_header", "repeat", true)?;
    let level = header_level(args)?;
    let mut content = Content::grid_header(body, repeat);
    let Content::GridHeader(header) = &mut content else { unreachable!() };
    std::sync::Arc::make_mut(header).level = level;
    Ok(Value::Content(content))
}

/// `grid_footer(body, repeat: true)` → `Content::GridFooter`.
///
/// **P224.B** — par simétrico com `native_grid_header`. Implementação
/// idêntica linha-a-linha excepto naming `header → footer`.
pub fn native_grid_footer(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    // P772i — colectar todos os argumentos posicionais, não só o primeiro
    // (mesmo bug de `native_grid_header`, ver comentário lá).
    let mut cell_values: Vec<Content> = Vec::with_capacity(args.items.len());
    for v in args.items.iter() {
        reject_nested_group(v)?;
        let classified = match v {
            Value::Content(c) => Value::Content(c.source_body().clone()),
            other => other.clone(),
        };
        match &classified {
            Value::Content(c) => cell_values.push(c.clone()),
            Value::Str(s) => cell_values.push(Content::text(s.as_str())),
            other => return Err(vec![found_diag(Span::detached(), &["content"], other)]),
        }
    }
    let body = Content::sequence(cell_values);

    for key in args.named.keys() {
        if !["repeat"].contains(&key.as_str()) {
            return Err(vec![unexpected_named_diag(Span::detached(), key)]);
        }
    }

    let repeat = extract_bool_with_default(args, "grid_footer", "repeat", true)?;

    Ok(Value::Content(Content::grid_footer(body, repeat)))
}

// ── Passo 159A (ADR-0060 Fase 2 — Bibliography + Cite par acoplado) ────────

/// One declarative cast shared by Table construction and native Table set.
pub(in crate::compiler) fn table_alignment(
    value: &Value,
    span: Span,
) -> SourceResult<crate::entities::elements::table::TableAlignment> {
    use crate::entities::elements::table::TableAlignment;
    fn member(
        value: &Value,
        span: Span,
    ) -> SourceResult<Option<crate::entities::layout_types::Align2D>> {
        match value {
            Value::Auto => Ok(None),
            Value::Align(align) => Ok(Some(*align)),
            other @ (Value::None
            | Value::Bool(..)
            | Value::Int(..)
            | Value::Float(..)
            | Value::Str(..)
            | Value::Array(..)
            | Value::Dict(..)
            | Value::Module(..)
            | Value::Datetime(..)
            | Value::Func(..)
            | Value::Content(..)
            | Value::LocatedContent(..)
            | Value::Length(..)
            | Value::Relative(..)
            | Value::Ratio(..)
            | Value::Angle(..)
            | Value::Color(..)
            | Value::Stroke(..)
            | Value::Fraction(..)
            | Value::Location(..)
            | Value::Gradient(..)
            | Value::Regex(..)
            | Value::Tiling(..)
            | Value::Bytes(..)
            | Value::Decimal(..)
            | Value::Duration(..)
            | Value::Version(..)
            | Value::Selector(..)
            | Value::Symbol(..)
            | Value::Args(..)
            | Value::State(..)
            | Value::Counter(..)
            | Value::Label(..)
            | Value::Dir(..)
            | Value::Path(..)
            | Value::Type(..)
            | Value::SpotColorant(..)) => {
                Err(vec![found_diag(span, &["alignment", "auto"], other)])
            }
        }
    }
    match value {
        Value::Auto => Ok(TableAlignment::Auto),
        Value::Align(align) => Ok(TableAlignment::Uniform(*align)),
        Value::Array(items) => items
            .iter()
            .map(|item| member(item, span))
            .collect::<SourceResult<Vec<_>>>()
            .map(TableAlignment::Columns),
        // A function applies per cell when the table is realized.
        Value::Func(_) => Ok(TableAlignment::Auto),
        other @ (Value::None
        | Value::Bool(..)
        | Value::Int(..)
        | Value::Float(..)
        | Value::Str(..)
        | Value::Dict(..)
        | Value::Module(..)
        | Value::Datetime(..)
        | Value::Content(..)
        | Value::LocatedContent(..)
        | Value::Length(..)
        | Value::Relative(..)
        | Value::Ratio(..)
        | Value::Angle(..)
        | Value::Color(..)
        | Value::Stroke(..)
        | Value::Fraction(..)
        | Value::Location(..)
        | Value::Gradient(..)
        | Value::Regex(..)
        | Value::Tiling(..)
        | Value::Bytes(..)
        | Value::Decimal(..)
        | Value::Duration(..)
        | Value::Version(..)
        | Value::Selector(..)
        | Value::Symbol(..)
        | Value::Args(..)
        | Value::State(..)
        | Value::Counter(..)
        | Value::Label(..)
        | Value::Dir(..)
        | Value::Path(..)
        | Value::Type(..)
        | Value::SpotColorant(..)) => Err(vec![found_diag(
            span,
            &["alignment", "auto", "array", "function"],
            other,
        )]),
    }
}

/// Select the declaration at a placed column; no language callbacks or layout.
pub(in crate::compiler) fn table_alignment_at(
    declaration: &crate::entities::elements::table::TableAlignment,
    column: usize,
) -> Option<crate::entities::layout_types::Align2D> {
    use crate::entities::elements::table::TableAlignment;
    match declaration {
        TableAlignment::Auto => None,
        TableAlignment::Uniform(align) => Some(*align),
        TableAlignment::Columns(columns) => {
            column.checked_rem(columns.len()).and_then(|index| columns[index])
        }
    }
}

#[cfg(test)]
mod cell_presence_tests {
    use super::*;
    use crate::contracts::world::World;
    use crate::entities::{
        args::ArgOccurrence,
        font_book::FontBook,
        source::Source,
        world_types::{Bytes, Datetime, FileError, FileResult, Font, Library},
    };
    #[derive(Default)]
    struct NullWorld {
        library: Library,
        book: FontBook,
    }
    impl World for NullWorld {
        fn library(&self) -> &Library {
            &self.library
        }
        fn book(&self) -> &FontBook {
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
        fn font(&self, _: usize) -> Option<Font> {
            None
        }
        fn today(
            &self,
            _: Option<crate::entities::duration::Duration>,
        ) -> Option<Datetime> {
            None
        }
    }
    fn cell(field: &str, value: Value) -> SourceResult<Value> {
        let world = NullWorld::default();
        let args = Args::from_occurrences(
            Span::detached(),
            vec![
                ArgOccurrence {
                    name: None,
                    value: Value::Content(Content::text("a")),
                    span: Span::detached(),
                    value_span: Span::detached(),
                },
                ArgOccurrence {
                    name: Some(field.into()),
                    value,
                    span: Span::detached(),
                    value_span: Span::from_range(world.main(), 7..11),
                },
            ],
        );
        native_table_cell(&mut EvalContext::new(), &args, &world, world.main())
    }
    #[test]
    fn cell_presence_explicit_none_remains_known() {
        for name in ["fill", "stroke"] {
            let Value::Content(c) = cell(name, Value::None).unwrap() else {
                panic!("cell content")
            };
            assert_eq!(c.get_field(name), Some(Value::None));
            assert_eq!(
                Content::table_cell(Content::text("a"), None, None, None, None)
                    .get_field(name),
                None
            );
        }
    }
    #[test]
    fn cell_presence_auto_survives_body_transformation() {
        for name in ["x", "y", "fill", "align", "inset", "breakable"] {
            let Value::Content(c) = cell(name, Value::Auto).unwrap() else {
                panic!("cell content")
            };
            assert_eq!(c.get_field(name), Some(Value::Auto));
            assert_eq!(
                c.map_text(&mut |s| s.to_uppercase()).get_field(name),
                Some(Value::Auto)
            );
            let mapped = c
                .map_content(&mut |c| {
                    if matches!(c, Content::Text(_)) {
                        Ok(Some(Content::text("b")))
                    } else {
                        Ok(None)
                    }
                })
                .unwrap();
            assert_eq!(mapped.get_field(name), Some(Value::Auto));
            let pre = c.map_content_pre(&mut |_| Ok(None)).unwrap();
            assert_eq!(pre.get_field(name), Some(Value::Auto));
            let normalized = crate::compiler::eval::table::normalize_table_cell(
                &Value::Content(c.clone()),
            )
            .unwrap();
            assert_eq!(
                normalized.presence,
                match &c {
                    Content::TableCell(e) => e.presence,
                    _ => unreachable!(),
                }
            );
            assert_eq!(
                mapped.get_field("body"),
                Some(Value::Content(Content::text("b")))
            );
        }
    }
    #[test]
    fn cell_presence_invalid_null_and_auto_use_value_span() {
        for (name, value, message) in [
            ("x", Value::None, "ExpectedFound(integer|auto, none)"),
            ("colspan", Value::Auto, "ExpectedFound(integer, auto)"),
            ("breakable", Value::None, "ExpectedFound(boolean|auto, none)"),
        ] {
            let error = cell(name, value).unwrap_err();
            assert_eq!(crate::entities::source_result::described(&error[0]), message);
            assert_eq!(
                error[0].span,
                Span::from_range(NullWorld::default().main(), 7..11)
            );
        }
    }
}

#[cfg(test)]
mod v16_table_tests {

    use crate::contracts::world::World;
    use crate::entities::{
        file_id::FileId,
        font_book::FontBook,
        source::Source,
        world_types::{Bytes, Datetime, FileError, FileResult, Font, Library},
    };
    struct TestWorld {
        library: Library,
        book: FontBook,
        source: Source,
    }
    impl TestWorld {
        fn new(text: &str) -> Self {
            Self {
                library: Library::new(),
                book: FontBook::new(),
                source: Source::new(
                    FileId::from_raw(std::num::NonZeroU16::new(1).unwrap()),
                    text.into(),
                )
                .expect("valid Source test fixture"),
            }
        }
    }
    impl World for TestWorld {
        fn library(&self) -> &Library {
            &self.library
        }
        fn book(&self) -> &FontBook {
            &self.book
        }
        fn main(&self) -> FileId {
            self.source.id()
        }
        fn source(&self, _: FileId) -> FileResult<Source> {
            Ok(self.source.clone())
        }
        fn file(&self, _: FileId) -> FileResult<Bytes> {
            Err(FileError::NotFound(Default::default()))
        }
        fn font(&self, _: usize) -> Option<Font> {
            None
        }
        fn today(
            &self,
            _: Option<crate::entities::duration::Duration>,
        ) -> Option<Datetime> {
            None
        }
    }

    use super::*;
    use crate::entities::elements::table_cell::{
        TableCellElem, TableCellKind, TableCellStage, TableCellStandaloneResolved,
        TableHeaderScope,
    };
    use std::sync::Arc;
    fn span(at: usize) -> Span {
        Span::from_range(TestWorld::new("").main(), at..at + 1)
    }
    fn sourced(c: Content) -> Content {
        Content::Source(Arc::new(crate::entities::content::SourceContent {
            body: c,
            span: span(1),
        }))
    }
    fn unwrap_value(v: Value) -> Content {
        let Value::Content(c) = v else { panic!("content") };
        c
    }
    fn raw(kind: TableCellKind) -> Content {
        let world = TestWorld::new("");
        let mut args = Args::positional(vec![Value::Content(Content::text("H"))]);
        args.span = span(3);
        for (name, n) in [("x", 0), ("colspan", 2), ("rowspan", 3)] {
            args.named.insert(name.into(), Value::Int(n));
        }
        let mut c = unwrap_value(
            native_table_cell(&mut EvalContext::new(), &args, &world, world.main())
                .unwrap(),
        );
        let Content::TableCell(cell) = &mut c else { panic!("cell") };
        Arc::make_mut(cell).kind = kind;
        c
    }
    fn header(c: Content) -> Content {
        let world = TestWorld::new("");
        let mut args = Args::positional(vec![Value::Content(c)]);
        args.span = span(9);
        args.named.insert("level".into(), Value::Int(2));
        unwrap_value(
            native_table_header(&mut EvalContext::new(), &args, &world, world.main())
                .unwrap(),
        )
    }
    fn header_cell(h: &Content) -> &TableCellElem {
        let Content::TableHeader(h) = h.source_body() else { panic!("header") };
        let Content::TableCell(c) = h.body.source_body() else { panic!("cell") };
        c
    }
    fn footer(c: Vec<Content>) -> Content {
        let world = TestWorld::new("");
        let mut args = Args::positional(c.into_iter().map(Value::Content).collect());
        args.span = span(9);
        unwrap_value(
            native_table_footer(&mut EvalContext::new(), &args, &world, world.main())
                .unwrap(),
        )
    }
    fn footer_body(c: &Content) -> &Content {
        let Content::TableFooter(f) = c.source_body() else { panic!("footer") };
        &f.body
    }
    fn assert_header(kind: TableCellKind, expected: TableCellKind) {
        let h = header(sourced(raw(kind)));
        let c = header_cell(&h);
        assert_eq!((c.x, c.colspan, c.rowspan), (Some(0), Some(2), Some(3)));
        assert_eq!(c.kind, expected);
        assert_eq!(c.source_span, span(3));
        assert!(c.presence.colspan && c.presence.rowspan);
        let Content::TableHeader(h) = h.source_body() else { panic!("header") };
        assert_eq!(h.body.source_span(), span(1));
        assert!(!matches!(c.body.source_body(), Content::TableCell(_)));
    }
    #[test]
    fn v16_table_header_source_auto() {
        assert_header(
            TableCellKind::Auto,
            TableCellKind::Header { level: 2, scope: TableHeaderScope::Column },
        );
    }
    #[test]
    fn v16_table_header_source_data() {
        assert_header(TableCellKind::Data, TableCellKind::Data);
    }
    #[test]
    fn v16_table_header_source_explicit_header() {
        let k = TableCellKind::Header { level: 7, scope: TableHeaderScope::Row };
        assert_header(k, k);
    }
    #[test]
    fn v16_table_header_raw_uses_value_origin() {
        let h = header(sourced(Content::text("raw")));
        let c = header_cell(&h);
        assert_eq!(c.source_span, span(1));
        assert!(c.stage().is_none());
        assert_eq!(c.body.plain_text(), "raw");
    }
    #[test]
    fn v16_table_header_preserves_prepared_occurrence() {
        let mut c = raw(TableCellKind::Data);
        let Content::TableCell(e) = &mut c else { panic!("cell") };
        let e = Arc::make_mut(e);
        e.standalone = Some(Arc::new(TableCellStandaloneResolved {
            visual: Content::text("shown"),
            stage: TableCellStage::Complete,
            guards: vec![41],
            properties: None,
        }));
        let h = header(sourced(c));
        let c = header_cell(&h);
        assert_eq!(c.stage(), Some(TableCellStage::Complete));
        assert_eq!(c.guards(), &[41]);
        assert_eq!(c.kind, TableCellKind::Data);
    }
    #[test]
    fn v16_table_footer_one_sequence_argument_is_one_raw_cell() {
        let arg = Content::Sequence(vec![Content::text("a"), Content::text("b")].into());
        let f = footer(vec![sourced(arg)]);
        let Content::TableCell(c) = footer_body(&f).source_body() else {
            panic!("one raw cell per argument")
        };
        assert_eq!(c.body.plain_text(), "ab");
        assert!(c.stage().is_none());
        assert!(c.resolved.is_none());
        assert_eq!(c.source_span, span(1));
        assert_eq!(footer_body(&f).source_span(), span(1));
    }
    #[test]
    fn v16_table_footer_explicit_cell_keeps_origin_and_properties() {
        let f = footer(vec![sourced(raw(TableCellKind::Data))]);
        assert_eq!(footer_body(&f).source_span(), span(1));
        let Content::TableCell(c) = footer_body(&f).source_body() else { panic!("cell") };
        assert_eq!((c.colspan, c.rowspan), (Some(2), Some(3)));
        assert_eq!(c.kind, TableCellKind::Data);
        assert_eq!(c.source_span, span(3));
    }
    #[test]
    fn v16_table_footer_two_arguments_are_two_raw_cells() {
        let f = footer(vec![Content::text("a"), Content::text("b")]);
        let Content::Sequence(items) = footer_body(&f).source_body() else {
            panic!("two cells")
        };
        assert_eq!(items.len(), 2);
        for c in items.iter() {
            let Content::TableCell(e) = c.source_body() else { panic!("raw cell") };
            assert!(e.stage().is_none());
        }
    }
    #[test]
    fn issue_8954_repeated_header_levels_keep_original_order() {
        let world = TestWorld::new("");
        let items = vec![
            Content::text("0"),
            Content::table_header(Content::text("A"), true),
            Content::table_header(Content::text("B"), true),
            Content::table_header(Content::text("C"), true),
            Content::text("1"),
        ];
        let value = native_table(
            &mut EvalContext::new(),
            &Args::positional(items.into_iter().map(Value::Content).collect()),
            &world,
            world.main(),
        )
        .expect("valid replacement headers must not be rejected");
        let Value::Content(table) = value else { panic!("table") };
        assert_eq!(table.plain_text(), "0 A B C 1");
    }
    fn headers(a: u32, b: u32) -> SourceResult<Value> {
        let h = |level| {
            let mut header = Content::table_header(
                sourced(raw(TableCellKind::Header {
                    level,
                    scope: TableHeaderScope::Column,
                })),
                true,
            );
            let Content::TableHeader(group) = &mut header else { unreachable!() };
            Arc::make_mut(group).level = level;
            header
        };
        let world = TestWorld::new("");
        native_table(
            &mut EvalContext::new(),
            &Args::positional(vec![Value::Content(h(a)), Value::Content(h(b))]),
            &world,
            world.main(),
        )
    }
    #[test]
    fn v16_table_header_source_levels_remain_distinct() {
        assert!(headers(2, 3).is_ok());
    }
    #[test]
    fn v16_table_header_source_duplicate_level_keeps_both_groups() {
        let Value::Content(Content::Table(table)) = headers(2, 2).unwrap() else {
            panic!("table")
        };
        assert_eq!(table.items.as_ref().unwrap().len(), 2);
    }

    #[test]
    fn batch_f_table_rejects_invalid_track_without_dropping_member() {
        use crate::entities::args::ArgOccurrence;
        let world = TestWorld::new("");
        let args = Args::from_occurrences(
            span(1),
            vec![ArgOccurrence {
                name: Some("columns".into()),
                value: Value::Array(vec![
                    Value::Length(crate::entities::layout_types::Length::pt(2.0)),
                    Value::Bool(true),
                    Value::Auto,
                ]),
                span: span(2),
                value_span: span(3),
            }],
        );
        let errors = native_table(&mut EvalContext::new(), &args, &world, world.main())
            .unwrap_err();
        assert_eq!(
            crate::entities::source_result::described(&errors[0]),
            "ExpectedFound(auto|relative length|fraction, boolean)"
        );
        assert_eq!(errors[0].span, span(3));
    }
    #[test]
    fn batch_f_table_track_counts_are_positive_and_columns_validate_first() {
        let world = TestWorld::new("");
        let mut args = Args::positional(vec![]);
        args.named.insert("rows".into(), Value::Bool(true));
        args.named.insert("columns".into(), Value::Int(0));
        let errors = native_table(&mut EvalContext::new(), &args, &world, world.main())
            .unwrap_err();
        assert_eq!(
            crate::entities::source_result::described(&errors[0]),
            "NumberMustBePositive"
        );
    }
    #[test]
    fn batch_f_table_preserves_valid_track_order_and_rows_presence() {
        use crate::entities::layout_types::TrackSizing;
        let world = TestWorld::new("");
        let mut args = Args::positional(vec![]);
        args.named.insert(
            "columns".into(),
            Value::Array(vec![
                Value::Float(3.0),
                Value::Str("auto".into()),
                Value::Fraction(2.0),
            ]),
        );
        args.named.insert("rows".into(), Value::Array(vec![]));
        let Value::Content(Content::Table(table)) =
            native_table(&mut EvalContext::new(), &args, &world, world.main()).unwrap()
        else {
            panic!("table")
        };
        assert_eq!(
            table.columns,
            vec![TrackSizing::Fixed(3.0), TrackSizing::Auto, TrackSizing::Fraction(2.0)]
        );
        assert_eq!(table.rows, vec![TrackSizing::Auto]);
        assert!(table.rows_explicit);
    }
}

#[cfg(test)]
mod declarative_alignment_tests {
    use super::*;
    use crate::contracts::world::World;
    use crate::entities::font_book::FontBook;
    use crate::entities::layout_types::{FrameItem, FrameVisitor};
    use crate::entities::module::Module;
    use crate::entities::source::Source;
    use crate::entities::world_types::{
        Bytes, Datetime, FileError, FileResult, Font, Library,
    };
    struct TestWorld {
        library: Library,
        book: FontBook,
        source: Source,
    }

    impl TestWorld {
        fn new(text: &str) -> Self {
            Self {
                library: Library::new(),
                book: FontBook::new(),
                source: Source::new(
                    FileId::from_raw(std::num::NonZeroU16::new(1).unwrap()),
                    text.into(),
                )
                .expect("valid table alignment source fixture"),
            }
        }
    }

    impl World for TestWorld {
        fn library(&self) -> &Library {
            &self.library
        }
        fn book(&self) -> &FontBook {
            &self.book
        }
        fn main(&self) -> FileId {
            self.source.id()
        }
        fn source(&self, _: FileId) -> FileResult<Source> {
            Ok(self.source.clone())
        }
        fn file(&self, _: FileId) -> FileResult<Bytes> {
            Err(FileError::NotFound(Default::default()))
        }
        fn font(&self, _: usize) -> Option<Font> {
            None
        }
        fn today(
            &self,
            _: Option<crate::entities::duration::Duration>,
        ) -> Option<Datetime> {
            None
        }
    }

    fn run(text: &str) -> SourceResult<Module> {
        let world = TestWorld::new(text);
        crate::compiler::eval::eval_for_test(&world, &world.source)
    }
    fn positions(text: &str) -> Vec<(String, f64, f64)> {
        let source = format!("#set page(width:320pt,height:320pt,margin:20pt)\n{text}");
        let module =
            run(&source).unwrap_or_else(|e| panic!("source must evaluate: {e:?}"));
        let doc = crate::compiler::layout::layout(module.content().unwrap());
        struct Words(Vec<(String, f64, f64)>);
        impl FrameVisitor for Words {
            fn visit_text(&mut self, item: &FrameItem) {
                if let FrameItem::Text { text, pos, .. } = item {
                    if !text.trim().is_empty() {
                        self.0.push((text.to_string(), pos.x.0, pos.y.0));
                    }
                }
            }
        }
        let mut words = Words(Vec::new());
        for page in &doc.pages {
            words.visit_items(&page.items);
        }
        assert!(!words.0.is_empty(), "source must retain visible words");
        words.0
    }
    fn same_geometry(actual: &str, expected: &str) {
        let a = positions(actual);
        let b = positions(expected);
        assert_eq!(a.len(), b.len(), "{a:?} vs {b:?}");
        for (a, b) in a.iter().zip(&b) {
            assert_eq!(a.0, b.0);
            assert!(
                (a.1 - b.1).abs() < 0.001 && (a.2 - b.2).abs() < 0.001,
                "{a:?} vs {b:?}"
            );
        }
    }
    #[test]
    fn table_declarative_array() {
        same_geometry("#table(columns:(1fr,1fr),align:(left,right),[AA],[BBBB],[CCC],[D])","#table(columns:(1fr,1fr),table.cell(align:left)[AA],table.cell(align:right)[BBBB],table.cell(align:left)[CCC],table.cell(align:right)[D])");
    }
    #[test]
    fn table_declarative_cycle() {
        same_geometry("#table(columns:(1fr,1fr,1fr),align:(left,right),[AA],[BBBB],[CCC],[D],[EE],[FFFF])","#table(columns:(1fr,1fr,1fr),table.cell(align:left)[AA],table.cell(align:right)[BBBB],table.cell(align:left)[CCC],table.cell(align:left)[D],table.cell(align:right)[EE],table.cell(align:left)[FFFF])");
    }
    #[test]
    fn table_declarative_empty() {
        same_geometry(
            "#table(columns:2,align:(),[AA],[BBBB])",
            "#table(columns:2,[AA],[BBBB])",
        );
    }
    #[test]
    fn table_declarative_auto() {
        same_geometry(
            "#table(columns:2,align:auto,[AA],[BBBB])",
            "#table(columns:2,[AA],[BBBB])",
        );
    }
    #[test]
    fn table_declarative_set_array() {
        same_geometry("#set table(align:(left,right))\n#table(columns:(1fr,1fr),[AA],[BBBB])","#table(columns:(1fr,1fr),table.cell(align:left)[AA],table.cell(align:right)[BBBB])");
    }
    #[test]
    fn table_declarative_alias_set() {
        same_geometry("#let tab=table\n#set tab(align:(left,right))\n#tab(columns:(1fr,1fr),[AA],[BBBB])","#table(columns:(1fr,1fr),table.cell(align:left)[AA],table.cell(align:right)[BBBB])");
    }
    #[test]
    fn table_declarative_late_insertion() {
        same_geometry(
            "#let t=table(columns:(1fr,1fr),[AA],[BBBB])\n#set table(align:right)\n#t",
            "#table(columns:(1fr,1fr),align:right,[AA],[BBBB])",
        );
    }
    #[test]
    fn table_declarative_explicit_auto_stops_inheritance() {
        same_geometry(
            "#set table(align:right)\n#table(columns:(1fr,1fr),align:auto,[AA],[BBBB])",
            "#table(columns:(1fr,1fr),[AA],[BBBB])",
        );
    }
    #[test]
    fn table_declarative_explicit_scalar_overrides() {
        same_geometry("#set table(align:(left,right))\n#table(columns:(1fr,1fr),align:left,[AA],[BBBB])","#table(columns:(1fr,1fr),align:left,[AA],[BBBB])");
    }
    #[test]
    fn table_declarative_cell_partial_axes() {
        same_geometry("#table(columns:(1fr,1fr),rows:40pt,align:(right,left),table.cell(align:bottom)[AA],[BBBB])","#table(columns:(1fr,1fr),rows:40pt,table.cell(align:right+bottom)[AA],table.cell(align:left)[BBBB])");
    }
    #[test]
    fn table_declarative_span_origin() {
        same_geometry("#table(columns:(1fr,1fr,1fr),align:(left,center,right),table.cell(x:1,y:0,colspan:2)[SPAN],[AA],[B])","#table(columns:(1fr,1fr,1fr),table.cell(x:1,y:0,colspan:2,align:center)[SPAN],table.cell(align:left)[AA],table.cell(align:left)[B])");
    }
    #[test]
    fn table_declarative_header_footer() {
        same_geometry("#table(columns:(1fr,1fr),align:(left,right),table.header[HA][HB],[AA],[BBBB],table.footer[FA][FB])","#table(columns:(1fr,1fr),table.header(table.cell(align:left)[HA],table.cell(align:right)[HB]),table.cell(align:left)[AA],table.cell(align:right)[BBBB],table.footer(table.cell(align:left)[FA],table.cell(align:right)[FB]))");
    }
    #[test]
    fn table_declarative_local_style_restores() {
        same_geometry("#{set table(align:right);table(columns:(1fr,1fr),[AA],[BBBB])}\n#table(columns:(1fr,1fr),[CCC],[D])","#table(columns:(1fr,1fr),align:right,[AA],[BBBB])\n#table(columns:(1fr,1fr),[CCC],[D])");
    }
    #[test]
    fn table_declarative_false_condition() {
        same_geometry(
            "#set table(align:panic(\"BAD\")) if false\n#table(columns:2,[AA],[BBBB])",
            "#table(columns:2,[AA],[BBBB])",
        );
    }

    #[test]
    fn table_declarative_none_is_rejected() {
        let errors = run("#table(align:none,[A])").expect_err("runtime none must reject");
        assert!(
            errors.iter().any(|e| crate::entities::source_result::described(e)
                .contains("ExpectedFound")
                && crate::entities::source_result::described(e).contains("none")),
            "{errors:?}"
        );
    }
    #[test]
    fn table_declarative_invalid_set_is_validated_when_unused() {
        let text = "#set table(align:(left,true))\nNONE";
        let world = TestWorld::new(text);
        let errors = crate::compiler::eval::eval_for_test(&world, &world.source)
            .expect_err("unused invalid style must reject");
        let error = errors
            .iter()
            .find(|e| {
                crate::entities::source_result::described(e)
                    .contains("ExpectedFound(alignment|auto, boolean)")
            })
            .unwrap_or_else(|| panic!("{errors:?}"));
        let start = text.find("(left,true)").unwrap();
        assert_eq!(
            world.source.span_byte_range(error.span),
            Some(start..start + "(left,true)".len())
        );
    }
    #[test]
    fn table_declarative_function_set_applies_per_cell() {
        // A declared alignment function runs per cell, and only for tables.
        run("#set table(align:(x,y)=>panic(\"MUST_NOT_EXECUTE\"))\nNONE")
            .expect("no table, no call");
        let errors = run("#set table(align:(x,y)=>panic(\"CALLED\"))\n#table[A]")
            .expect_err("the function runs for the cell");
        assert!(
            errors
                .iter()
                .any(|e| crate::entities::source_result::described(e).contains("CALLED")),
            "{errors:?}"
        );
    }
    #[test]
    fn table_declarative_set_evaluates_argument_once() {
        run("#let n=0\n#set table(align:{n+=1;right})\n#assert.eq(n,1)\n#table(columns:2,[A],[B])").expect("style expression once");
    }
    #[test]
    fn table_declarative_hidden_table_does_not_visit_cells() {
        let module=run("#show table: it=>[HIDDEN]\n#show table.cell: it=>panic(\"CELL\")\n#table(columns:2,align:(left,right),[A],[B])").expect("hidden cells must not run");
        assert_eq!(module.content().unwrap().plain_text().trim(), "HIDDEN");
    }
}

#[cfg(test)]
mod value_cast_parity_tests {
    use crate::entities::value::Value;

    #[derive(Default)]
    struct TestWorld {
        library: crate::entities::world_types::Library,
        book: crate::entities::font_book::FontBook,
    }
    impl crate::contracts::world::World for TestWorld {
        fn library(&self) -> &crate::entities::world_types::Library {
            &self.library
        }
        fn book(&self) -> &crate::entities::font_book::FontBook {
            &self.book
        }
        fn main(&self) -> crate::entities::file_id::FileId {
            crate::entities::file_id::FileId::from_raw(
                std::num::NonZeroU16::new(1).unwrap(),
            )
        }
        fn source(
            &self,
            _: crate::entities::file_id::FileId,
        ) -> crate::entities::world_types::FileResult<crate::entities::source::Source>
        {
            Err(crate::entities::world_types::FileError::NotFound(Default::default()))
        }
        fn file(
            &self,
            _: crate::entities::file_id::FileId,
        ) -> crate::entities::world_types::FileResult<crate::entities::world_types::Bytes>
        {
            Err(crate::entities::world_types::FileError::NotFound(Default::default()))
        }
        fn font(&self, _: usize) -> Option<crate::entities::world_types::Font> {
            None
        }
        fn today(
            &self,
            _: Option<crate::entities::duration::Duration>,
        ) -> Option<crate::entities::world_types::Datetime> {
            None
        }
    }

    fn evaluate(expression: &str) -> Value {
        crate::compiler::eval::eval_expression(&TestWorld::default(), expression)
            .0
            .unwrap_or_else(|errors| panic!("{expression}: {errors:?}"))
    }

    fn holds(expression: &str) {
        assert_eq!(evaluate(expression), Value::Bool(true), "{expression}");
    }

    #[test]
    fn cell_inset_dictionary_and_auto_fields() {
        holds("type(grid.cell(inset: (top: 0pt))[a]) == content");
        holds("type(table.cell(inset: (bottom: 0pt))[a]) == content");
        holds("type(grid.cell(breakable: auto, fill: auto, align: auto)[a]) == content");
    }
}

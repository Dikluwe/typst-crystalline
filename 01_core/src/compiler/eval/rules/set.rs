//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/eval/rules/set.md
//! @prompt-hash 03b7c727
//! @layer L1
//! @updated 2026-10-24
//!
//! Comportamento de `eval/rules::set`.

use super::*;
use crate::compiler::eval::operators::error_formatting::vanilla_type_name;

mod page;
pub(in crate::compiler::eval) mod schema;
mod text;

use self::page::eval_set_page;
use self::text::eval_set_text;

pub(crate) fn eval_set_rule(
    set: SetRule<'_>,
    scopes: &mut Scopes<'_>,
    ctx: &mut EvalContext,
    engine: &mut Engine<'_>,
) -> SourceResult<Value> {
    let before = engine.styles.clone();
    let outer = ctx.set_args.replace((set.args().span(), None));
    let applied = apply_set_rule(set, scopes, ctx, engine);
    let captured = std::mem::replace(&mut ctx.set_args, outer).and_then(|(_, args)| args);
    let result = applied?;
    let changed = !engine.styles.same_top(&before);
    if set.condition().is_none() || changed {
        record_declared(set, captured, scopes, ctx, engine);
    }
    Ok(result)
}

/// Record the arguments a set rule declared, for get rules.
fn record_declared(
    set: SetRule<'_>,
    captured: Option<crate::entities::args::Args>,
    scopes: &mut Scopes<'_>,
    ctx: &mut EvalContext,
    engine: &mut Engine<'_>,
) {
    if !rereadable(set.target().to_untyped()) {
        return;
    }
    let Ok(Value::Func(function)) = eval_expr(set.target(), scopes, ctx, engine) else {
        return;
    };
    let Some(element) = schema::element_key(&function) else { return };
    // Arguments are evaluated once; a rule that evaluated them item by item is
    // evaluated again only when that cannot change any binding.
    let args = match captured {
        Some(args) => args,
        None if rereadable(set.args().to_untyped()) => {
            match call_dispatch::eval_args(set.args(), scopes, ctx, engine) {
                Ok(args) => args,
                Err(_) => return,
            }
        }
        None => return,
    };
    let entries = schema::declarations(element, &args);
    if entries.is_empty() {
        return;
    }
    // The declarations take a level of their own, so the levels the rule
    // pushed keep their identity.
    *engine.styles = engine.styles.push(crate::entities::style_chain::StyleDelta {
        declared: entries,
        ..crate::entities::style_chain::StyleDelta::empty()
    });
}

/// Whether evaluating the syntax again can change no binding: it assigns
/// nothing and calls no mutating method.
fn rereadable(node: &crate::entities::syntax_node::SyntaxNode) -> bool {
    use crate::entities::syntax_kind::SyntaxKind;
    let mutating = match node.kind() {
        SyntaxKind::PlusEq | SyntaxKind::HyphEq | SyntaxKind::StarEq | SyntaxKind::SlashEq => true,
        SyntaxKind::Binary => node.children().any(|child| child.kind() == SyntaxKind::Eq),
        SyntaxKind::FieldAccess => node
            .children()
            .last()
            .is_some_and(|field| matches!(field.text_str(), "push" | "pop" | "insert" | "remove")),
        _ => false,
    };
    !mutating && node.children().all(rereadable)
}

fn apply_set_rule(
    set: SetRule<'_>,
    scopes: &mut Scopes<'_>,
    ctx: &mut EvalContext,
    engine: &mut Engine<'_>,
) -> SourceResult<Value> {
    // A condição governa também resolução do target, gates e argumentos.
    if let Some(condition) = set.condition() {
        match eval_expr(condition, scopes, ctx, engine)? {
            Value::Bool(false) => return Ok(Value::None),
            Value::Bool(true) => {}
            other => {
                return Err(vec![SourceDiagnostic::error(
                    condition.span(),
                    format!("expected boolean, found {}", vanilla_type_name(&other)),
                )]);
            }
        }
    }
    fn pure_path(expr: Expr<'_>) -> bool {
        match expr {
            Expr::Ident(_) => true,
            Expr::FieldAccess(f) => pure_path(f.target()),
            Expr::Text(_)
            | Expr::Space(_)
            | Expr::Linebreak(_)
            | Expr::Parbreak(_)
            | Expr::Escape(_)
            | Expr::Shorthand(_)
            | Expr::SmartQuote(_)
            | Expr::Strong(_)
            | Expr::Emph(_)
            | Expr::Raw(_)
            | Expr::Link(_)
            | Expr::Label(_)
            | Expr::Ref(_)
            | Expr::Heading(_)
            | Expr::ListItem(_)
            | Expr::EnumItem(_)
            | Expr::TermItem(_)
            | Expr::Equation(_)
            | Expr::Math(_)
            | Expr::MathText(_)
            | Expr::MathIdent(_)
            | Expr::MathShorthand(_)
            | Expr::MathAlignPoint(_)
            | Expr::MathDelimited(_)
            | Expr::MathAttach(_)
            | Expr::MathPrimes(_)
            | Expr::MathFrac(_)
            | Expr::MathRoot(_)
            | Expr::None(_)
            | Expr::Auto(_)
            | Expr::Bool(_)
            | Expr::Int(_)
            | Expr::Float(_)
            | Expr::Numeric(_)
            | Expr::Str(_)
            | Expr::CodeBlock(_)
            | Expr::ContentBlock(_)
            | Expr::Parenthesized(_)
            | Expr::Array(_)
            | Expr::Dict(_)
            | Expr::Unary(_)
            | Expr::Binary(_)
            | Expr::FuncCall(_)
            | Expr::Closure(_)
            | Expr::LetBinding(_)
            | Expr::DestructAssignment(_)
            | Expr::SetRule(_)
            | Expr::ShowRule(_)
            | Expr::Contextual(_)
            | Expr::Conditional(_)
            | Expr::WhileLoop(_)
            | Expr::ForLoop(_)
            | Expr::ModuleImport(_)
            | Expr::ModuleInclude(_)
            | Expr::LoopBreak(_)
            | Expr::LoopContinue(_)
            | Expr::FuncReturn(_) => false,
        }
    }
    let target_function = if pure_path(set.target()) {
        match eval_expr(set.target(), scopes, ctx, engine)? {
            Value::Func(function) => Some(function),
            Value::Type(_) => return Err(not_an_element(&set)),
            other => {
                return Err(vec![SourceDiagnostic::error(
                    set.target().span(),
                    format!("expected function, found {}", vanilla_type_name(&other)),
                )])
            }
        }
    } else {
        None
    };
    let element = target_function.as_ref().and_then(schema::element_key);
    if let Some(function) = &target_function {
        let settable = element.is_some()
            || function.element_name().is_some()
            || matches!(function.repr(), crate::entities::func::FuncRepr::Format(..));
        if !settable {
            return Err(not_an_element(&set));
        }
    }
    let native_target = target_function.as_ref().and_then(|f| f.native_fn_addr());
    if native_target.is_some_and(|call| {
        std::ptr::fn_addr_eq(
            call,
            crate::compiler::stdlib::native_footnote as fn(_, _, _, _) -> _,
        )
    }) {
        let args = call_dispatch::eval_args(set.args(), scopes, ctx, engine)?;
        let mut styles = engine.styles.clone();
        for arg in args.occurrence_sequence() {
            // `none` e função: extensão existente e alcance ainda sem efeito.
            if !matches!(
                (arg.name.as_deref(), &arg.value),
                (Some("numbering"), Value::None)
            ) {
                schema::check("footnote", &args)?;
            }
            if matches!(arg.value, Value::Func(_)) {
                warn_no_effect(engine, "footnote", &arg, args.span);
                continue;
            }
            styles = styles.push_custom("footnote.numbering", arg.value);
        }
        *engine.styles = styles;
        return Ok(Value::None);
    }
    if native_target.is_some_and(|call| {
        std::ptr::fn_addr_eq(
            call,
            crate::compiler::stdlib::native_footnote_entry as fn(_, _, _, _) -> _,
        )
    }) {
        let args = call_dispatch::eval_args(set.args(), scopes, ctx, engine)?;
        let mut styles = engine.styles.clone();
        for arg in args.occurrence_sequence() {
            let Some(name) = arg.name.as_deref() else {
                return Err(vec![SourceDiagnostic::error(
                    arg.span,
                    "unexpected argument",
                )]);
            };
            let value = match name {
                "indent" | "gap" | "clearance" => {
                    if !matches!(arg.value, Value::Length(_)) {
                        return Err(vec![expected_length_error(
                            &arg.value,
                            arg.value_span,
                        )]);
                    }
                    arg.value.clone()
                }
                "separator" => match &arg.value {
                    Value::Content(_) | Value::None => arg.value.clone(),
                    Value::Str(text) => Value::Content(Content::text(text.as_str())),
                    value => {
                        return Err(vec![SourceDiagnostic::error(
                            arg.value_span,
                            format!(
                                "expected content, found {}",
                                vanilla_type_name(value)
                            ),
                        )])
                    }
                },
                _ => {
                    return Err(vec![SourceDiagnostic::error(
                        arg.span,
                        format!("unexpected argument: {name}"),
                    )])
                }
            };
            styles = styles.push_custom(format!("footnote.entry.{name}"), value);
        }
        *engine.styles = styles;
        return Ok(Value::None);
    }
    if native_target.is_some_and(|call| {
        std::ptr::fn_addr_eq(
            call,
            crate::compiler::eval::bindings::native_sequence as fn(_, _, _, _) -> _,
        )
    }) {
        let args = call_dispatch::eval_args(set.args(), scopes, ctx, engine)?;
        let extra = if let Some(arg) =
            args.occurrences.as_ref().and_then(|items| items.first())
        {
            Some((arg.span.or(args.span), arg.name.as_deref()))
        } else if !args.items.is_empty() {
            Some((args.span, None))
        } else {
            args.named.first().map(|(name, _)| (args.span, Some(name.as_str())))
        };
        if let Some((span, name)) = extra {
            let message = name.map_or_else(
                || "unexpected argument".to_string(),
                |name| format!("unexpected argument: {name}"),
            );
            return Err(vec![SourceDiagnostic::error(span, message)]);
        }
        return Ok(Value::None);
    }
    if let Some(call) = native_target {
        use crate::compiler::stdlib::{
            native_move, native_rotate, native_scale, native_skew,
        };
        let family = [
            (native_move as fn(_, _, _, _) -> _, "move"),
            (native_rotate as fn(_, _, _, _) -> _, "rotate"),
            (native_scale as fn(_, _, _, _) -> _, "scale"),
            (native_skew as fn(_, _, _, _) -> _, "skew"),
        ]
        .into_iter()
        .find(|(candidate, _)| std::ptr::fn_addr_eq(call, *candidate));
        if let Some((_, name)) = family {
            let args = call_dispatch::eval_args(set.args(), scopes, ctx, engine)?;
            let mut occurrences = args.occurrence_sequence();
            let mut positional_seen = false;
            for arg in &occurrences {
                if arg.name.is_none() {
                    let valid = !positional_seen
                        && match name {
                            "rotate" => matches!(arg.value, Value::Angle(_)),
                            "scale" => matches!(
                                arg.value,
                                Value::Auto | Value::Ratio(_) | Value::Length(_)
                            ),
                            _ => false,
                        };
                    if !valid {
                        return Err(vec![SourceDiagnostic::error(
                            arg.span,
                            "unexpected argument",
                        )]);
                    }
                    positional_seen = true;
                }
            }
            occurrences.push(crate::entities::args::ArgOccurrence {
                name: None,
                value: Value::Content(Content::Empty),
                span: args.span,
                value_span: args.span,
            });
            let constructor_args = Args::from_occurrences(args.span, occurrences);
            let Value::Content(content) =
                call(ctx, &constructor_args, engine.world, engine.current_file)?
            else {
                unreachable!("transform constructor")
            };
            let names: &[&str] = match name {
                "move" => &["dx", "dy"],
                "rotate" => &["angle", "origin", "reflow"],
                "scale" => &["x", "y", "origin", "reflow"],
                "skew" => &["ax", "ay", "origin", "reflow"],
                _ => unreachable!(),
            };
            let mut styles = engine.styles.clone();
            for field in names {
                if let Some(mut value) = content.get_field(field) {
                    let key = format!("{name}.{field}");
                    if let Value::Align(a) = &mut value {
                        if let Some(Value::Align(inherited)) = styles.custom(&key) {
                            a.h = a.h.or(inherited.h);
                            a.v = a.v.or(inherited.v);
                        }
                    }
                    styles = styles.push_custom(key, value);
                }
            }
            *engine.styles = styles;
            return Ok(Value::None);
        }
    }
    let cell_target = native_target.is_some_and(|call| {
        std::ptr::fn_addr_eq(
            call,
            crate::compiler::stdlib::native_table_cell as fn(_, _, _, _) -> _,
        )
    });
    if cell_target {
        let mut args = call_dispatch::eval_args(set.args(), scopes, ctx, engine)?;
        for occurrence in args.occurrence_sequence() {
            match occurrence.name.as_deref() {
                Some(
                    "x" | "y" | "colspan" | "rowspan" | "fill" | "stroke" | "align"
                    | "inset" | "breakable",
                ) => {}
                Some(name) => {
                    return Err(vec![SourceDiagnostic::error(
                        occurrence.span,
                        format!("unexpected argument: {name}"),
                    )])
                }
                None => {
                    return Err(vec![SourceDiagnostic::error(
                        occurrence.span,
                        "unexpected argument",
                    )])
                }
            }
        }
        // Valores da linguagem que a célula ainda não consome.
        for occurrence in args.occurrence_sequence() {
            let name = occurrence.name.as_deref().unwrap_or_default();
            let paint = matches!(occurrence.value, Value::Gradient(_) | Value::Tiling(_));
            let dictionary = matches!(occurrence.value, Value::Dict(_));
            if (matches!(name, "fill" | "stroke") && paint)
                || (name == "stroke" && dictionary)
            {
                warn_no_effect(engine, "table.cell", &occurrence, args.span);
                args.named.shift_remove(name);
            }
        }
        let mut declared = args.named.clone();
        if let Some(value) = args.named.get("inset") {
            if !matches!(value,Value::Auto) && crate::entities::elements::table_cell::TableCellProperties::style_inset(value).is_none() {
                let span=args.occurrence_sequence().iter().rev().find(|a|a.name.as_deref()==Some("inset")).map(|a|a.value_span).unwrap_or(args.span);
                return Err(vec![type_mismatch("relative length, dictionary, or auto",value,span)]);
            }
            args.named.shift_remove("inset");
        }
        args.items.push(Value::Content(Content::Empty));
        let Value::Content(Content::TableCell(parsed)) =
            crate::compiler::stdlib::native_table_cell(
                ctx,
                &args,
                engine.world,
                engine.current_file,
            )?
        else {
            unreachable!()
        };
        if let Some(stroke) = &parsed.stroke {
            let inherited = match engine.styles.custom("cell.stroke") {
                Some(Value::Stroke(s)) => Some(s.as_ref()),
                _ => None,
            };
            declared.insert("stroke".into(),Value::from(crate::entities::elements::table_cell::TableCellProperties::fold_stroke(stroke,inherited)));
        }
        let mut styles = engine.styles.clone();
        for (name, value) in declared {
            styles = styles.push_custom(format!("cell.{name}"), value);
        }
        *engine.styles = styles;
        return Ok(Value::None);
    }
    // Extrair target — deve ser um Ident (ex: "text").
    // Targets suportados: heading, page, figure, text. Outros emitem
    // warning via Sink (Passo 107, encerra DEBT-49).
    let written = set.target().to_untyped().text_str().to_owned();
    let target = match (element, set.target()) {
        (Some(element), Expr::Ident(_)) => element.to_owned(),
        _ => written,
    };
    let target_span = set.target().to_untyped().span();
    if target == "block" {
        let args = call_dispatch::eval_args(set.args(), scopes, ctx, engine)?;
        schema::check("block", &args)?;
        let mut styles = engine.styles.clone();
        for arg in args.occurrence_sequence() {
            let name = arg.name.as_deref().unwrap_or_default();
            let keys: &[&str] = match name {
                "spacing" => &["block.spacing", "block.above", "block.below"],
                _ => &[],
            };
            let key = format!("block.{name}");
            match crate::compiler::stdlib::declare_block(
                name,
                &arg.value,
                styles.custom(&key),
            ) {
                Some(value) => {
                    for key in keys {
                        styles = styles.push_custom(*key, value.clone());
                    }
                    if keys.is_empty() {
                        styles = styles.push_custom(key, value);
                    }
                }
                None => warn_no_effect(engine, "block", &arg, args.span),
            }
        }
        *engine.styles = styles;
        return Ok(Value::None);
    }

    if target == "outline" {
        let args = call_dispatch::eval_args(set.args(), scopes, ctx, engine)?;
        for arg in args.occurrence_sequence() {
            // `indent: true` é extensão existente.
            if arg.name.as_deref() == Some("indent")
                && matches!(arg.value, Value::Bool(_))
            {
                *engine.styles = engine.styles.push_custom("outline.indent", arg.value);
                continue;
            }
            schema::check("outline", &single(&args, &arg))?;
            if arg.name.as_deref() == Some("indent")
                && matches!(arg.value, Value::Length(_) | Value::Func(_) | Value::Auto)
            {
                *engine.styles = engine.styles.push_custom("outline.indent", arg.value);
            } else if let Some(values) = crate::compiler::stdlib::declare_layout(
                "outline",
                arg.name.as_deref().unwrap_or_default(),
                &arg.value,
            ) {
                for (key, value) in values {
                    *engine.styles = engine.styles.push_custom(key, value);
                }
            } else {
                warn_no_effect(engine, "outline", &arg, args.span);
            }
        }
        return Ok(Value::None);
    }

    if target == "heading" {
        let args = crate::compiler::eval::call_dispatch::eval_args(
            set.args(),
            scopes,
            ctx,
            engine,
        )?;
        schema::check("heading", &args)?;
        for arg in args.occurrence_sequence() {
            if !matches!(
                arg.name.as_deref(),
                Some("numbering" | "supplement" | "offset")
            ) || matches!(
                (arg.name.as_deref(), &arg.value),
                (Some("numbering"), Value::Func(_))
            ) {
                warn_no_effect(engine, "heading", &arg, args.span);
            }
        }
        if let Some(value @ Value::Int(_)) = args.named.get("offset") {
            *engine.styles = engine.styles.push_custom("heading.offset", value.clone());
        }
        if let Some(value) = args.named.get("numbering") {
            let active = matches!(value, Value::Str(_));
            *engine.styles =
                engine.styles.push_custom("heading.numbering", Value::Bool(active));
            if let Value::Str(pattern) = value {
                *engine.styles = engine.styles.push_custom(
                    "heading.numbering.pattern",
                    Value::Str(pattern.clone()),
                );
            }
        }
        if let Some(value) = args.named.get("supplement") {
            if !matches!(
                value,
                Value::Auto
                    | Value::None
                    | Value::Str(_)
                    | Value::Content(_)
                    | Value::Func(_)
            ) {
                return Err(vec![type_mismatch(
                    "content, function, or auto",
                    value,
                    args.span,
                )]);
            }
            *engine.styles =
                engine.styles.push_custom("heading.supplement", value.clone());
        }
        return Ok(Value::None);
    }

    // Lote F-2 S2 / **B1** (P335): `#set math.equation(numbering:)` — target
    // **pontuado** (`FieldAccess` `math.equation`), que `text_str()` não capta
    // (nó interno → ""). Era a lacuna do P331 (sem produtor eval). Empurra para
    // a chain léxica; a equação assa o valor (`eval/mod.rs`). Paridade vanilla:
    // `lab/.../math/equation.rs` — numeração de equação de bloco.
    // P456: guarda o pattern string (não Bool) para formatar via format_counter,
    // análogo a figure.numbering (P454) e heading.numbering.pattern (P451).
    if matches!(&target_function, Some(function) if matches!(function.repr(),
        crate::entities::func::FuncRepr::Format(crate::entities::func::FormatElementKind::Html, _)))
    {
        let mut seen_pretty = false;
        for arg in set.args().items() {
            let value = match arg {
                Arg::Pos(expr) => eval_expr(expr, scopes, ctx, engine)?,
                Arg::Named(named) => eval_expr(named.expr(), scopes, ctx, engine)?,
                Arg::Spread(spread) => eval_expr(spread.expr(), scopes, ctx, engine)?,
            };

            let Arg::Named(named) = arg else {
                return Err(vec![SourceDiagnostic::error(
                    arg.to_untyped().span(),
                    "unexpected argument",
                )]);
            };
            let key = named.name().as_str();
            if key != "pretty" {
                return Err(vec![SourceDiagnostic::error(
                    named.name().to_untyped().span(),
                    format!("unexpected argument: {key}"),
                )]);
            }
            if seen_pretty {
                return Err(vec![SourceDiagnostic::error(
                    named.name().to_untyped().span(),
                    "duplicate argument: pretty",
                )]);
            }
            seen_pretty = true;

            let Value::Bool(pretty) = value else {
                let found = match &value {
                    Value::Int(_) => "integer",
                    Value::Str(_) => "string",
                    Value::Bool(_) => "boolean",
                    other => other.type_name(),
                };
                return Err(vec![SourceDiagnostic::error(
                    named.expr().span(),
                    format!("expected boolean, found {found}"),
                )]);
            };
            *engine.styles =
                engine.styles.push_custom("format.html.pretty", Value::Bool(pretty));
        }
        return Ok(Value::None);
    }
    if let Expr::FieldAccess(fa) = set.target() {
        if fa.target().to_untyped().text_str() == "format"
            && fa.field().to_untyped().text_str() == "svg"
        {
            let mut seen_pretty = false;
            for arg in set.args().items() {
                let Arg::Named(named) = arg else {
                    return Err(vec![SourceDiagnostic::error(
                        target_span,
                        "unexpected argument",
                    )]);
                };
                let key = named.name().as_str();
                if key != "pretty" {
                    return Err(vec![SourceDiagnostic::error(
                        named.name().to_untyped().span(),
                        format!("unexpected argument: {key}"),
                    )]);
                }
                if seen_pretty {
                    return Err(vec![SourceDiagnostic::error(
                        named.name().to_untyped().span(),
                        "duplicate argument: pretty",
                    )]);
                }
                seen_pretty = true;

                let value = eval_expr(named.expr(), scopes, ctx, engine)?;
                let Value::Bool(pretty) = value else {
                    let found = match &value {
                        Value::Int(_) => "integer",
                        Value::Str(_) => "string",
                        Value::Bool(_) => "boolean",
                        other => other.type_name(),
                    };
                    return Err(vec![SourceDiagnostic::error(
                        named.expr().span(),
                        format!("expected boolean, found {found}"),
                    )]);
                };
                *engine.styles =
                    engine.styles.push_custom("format.svg.pretty", Value::Bool(pretty));
            }
            return Ok(Value::None);
        }
        if fa.target().to_untyped().text_str() == "format"
            && fa.field().to_untyped().text_str() == "png"
        {
            let mut ppi = None;
            for arg in set.args().items() {
                let Arg::Named(named) = arg else {
                    return Err(vec![SourceDiagnostic::error(
                        target_span,
                        "unexpected argument",
                    )]);
                };
                let key = named.name().as_str();
                if key != "ppi" {
                    return Err(vec![SourceDiagnostic::error(
                        named.name().to_untyped().span(),
                        format!("unexpected argument: {key}"),
                    )]);
                }
                if ppi.is_some() {
                    return Err(vec![SourceDiagnostic::error(
                        named.name().to_untyped().span(),
                        "duplicate argument: ppi",
                    )]);
                }

                let value = eval_expr(named.expr(), scopes, ctx, engine)?;
                let value = match value {
                    Value::Int(value) => value as f64,
                    Value::Float(value) => value,
                    other => {
                        let found = match &other {
                            Value::Int(_) => "integer",
                            Value::Str(_) => "string",
                            Value::Bool(_) => "boolean",
                            value => value.type_name(),
                        };
                        return Err(vec![SourceDiagnostic::error(
                            named.expr().span(),
                            format!("expected float, found {found}"),
                        )]);
                    }
                };
                ppi = Some(value);
            }
            if let Some(ppi) = ppi {
                *engine.styles =
                    engine.styles.push_custom("format.png.ppi", Value::Float(ppi));
            }
            return Ok(Value::None);
        }
        if fa.target().to_untyped().text_str() == "format"
            && fa.field().to_untyped().text_str() == "pdf"
        {
            let mut seen_tagged = false;
            let mut seen_pretty = false;
            let mut seen_pages = false;
            let mut seen_standard = false;
            for arg in set.args().items() {
                let Arg::Named(named) = arg else {
                    return Err(vec![SourceDiagnostic::error(
                        target_span,
                        "unexpected argument",
                    )]);
                };
                let key = named.name().as_str();
                if key != "tagged"
                    && key != "pretty"
                    && key != "pages"
                    && key != "standard"
                {
                    return Err(vec![SourceDiagnostic::error(
                        named.name().to_untyped().span(),
                        format!("unexpected argument: {key}"),
                    )]);
                }

                if key == "tagged" {
                    if seen_tagged {
                        return Err(vec![SourceDiagnostic::error(
                            named.name().to_untyped().span(),
                            "duplicate argument: tagged",
                        )]);
                    }
                    seen_tagged = true;

                    let value = eval_expr(named.expr(), scopes, ctx, engine)?;
                    if !matches!(value, Value::Auto | Value::Bool(_)) {
                        let found = match &value {
                            Value::Int(_) => "integer",
                            Value::Str(_) => "string",
                            Value::Bool(_) => "boolean",
                            other => other.type_name(),
                        };
                        return Err(vec![SourceDiagnostic::error(
                            named.expr().span(),
                            format!("expected boolean or auto, found {found}"),
                        )]);
                    }
                    *engine.styles =
                        engine.styles.push_custom("format.pdf.tagged", value);
                } else if key == "pretty" {
                    if seen_pretty {
                        return Err(vec![SourceDiagnostic::error(
                            named.name().to_untyped().span(),
                            "duplicate argument: pretty",
                        )]);
                    }
                    seen_pretty = true;

                    let value = eval_expr(named.expr(), scopes, ctx, engine)?;
                    let Value::Bool(pretty) = value else {
                        let found = match &value {
                            Value::Int(_) => "integer",
                            Value::Str(_) => "string",
                            Value::Bool(_) => "boolean",
                            other => other.type_name(),
                        };
                        return Err(vec![SourceDiagnostic::error(
                            named.expr().span(),
                            format!("expected boolean, found {found}"),
                        )]);
                    };
                    *engine.styles = engine
                        .styles
                        .push_custom("format.pdf.pretty", Value::Bool(pretty));
                } else if key == "pages" {
                    // **P1468** — `pages`: `Value::Int`/`Dict`/`Array`/`None`,
                    // validado por completo aqui (mesmo momento do `set` que
                    // `tagged`/`pretty`); o `Value` já validado é inserido tal
                    // como recebido — a conversão para `PageRanges` tipado é
                    // feita por `compiler/layout/format_options.rs`.
                    if seen_pages {
                        return Err(vec![SourceDiagnostic::error(
                            named.name().to_untyped().span(),
                            "duplicate argument: pages",
                        )]);
                    }
                    seen_pages = true;

                    let value = eval_expr(named.expr(), scopes, ctx, engine)?;
                    let span = named.expr().span();
                    match &value {
                        Value::None => {}
                        Value::Int(_) | Value::Dict(_) => {
                            validate_pdf_page_range_element(&value, span)?;
                        }
                        Value::Array(items) => {
                            for item in items {
                                validate_pdf_page_range_element(item, span)?;
                            }
                        }
                        other => {
                            return Err(vec![SourceDiagnostic::error(
                                span,
                                format!(
                                    "expected integer, dictionary, array, or none, found {}",
                                    pdf_pages_found_name(other)
                                ),
                            )]);
                        }
                    }
                    *engine.styles = engine.styles.push_custom("format.pdf.pages", value);
                } else {
                    // **P1469** (escopo reduzido — contrato de linguagem) —
                    // `standard`: `Value::Str`/`Array<Str>`, validado por
                    // completo aqui (parsing dos 17 nomes + conflitos via
                    // `PdfStandards::new`, só para validar — o valor
                    // armazenado é o `Value::Array` normalizado, nunca o
                    // tipo L1). Não aceita `Value::None` (diferente de
                    // `pages`): a única forma de "documento não decide" é a
                    // ausência do named.
                    if seen_standard {
                        return Err(vec![SourceDiagnostic::error(
                            named.name().to_untyped().span(),
                            "duplicate argument: standard",
                        )]);
                    }
                    seen_standard = true;

                    let value = eval_expr(named.expr(), scopes, ctx, engine)?;
                    let span = named.expr().span();

                    let names: Vec<PdfStandard> = match &value {
                        Value::Str(s) => {
                            let Some(standard) = pdf_standard_from_name(s.as_str())
                            else {
                                return Err(vec![SourceDiagnostic::error(
                                    span,
                                    format!(
                                        "expected {}",
                                        pdf_standard_expected_list(true)
                                    ),
                                )]);
                            };
                            vec![standard]
                        }
                        Value::Array(items) => {
                            let mut collected = Vec::with_capacity(items.len());
                            for item in items {
                                match item {
                                    Value::Str(s) => {
                                        let Some(standard) =
                                            pdf_standard_from_name(s.as_str())
                                        else {
                                            return Err(vec![SourceDiagnostic::error(
                                                span,
                                                format!(
                                                    "expected {}",
                                                    pdf_standard_expected_list(false)
                                                ),
                                            )]);
                                        };
                                        collected.push(standard);
                                    }
                                    other => {
                                        return Err(vec![SourceDiagnostic::error(
                                            span,
                                            format!(
                                                "expected {}, found {}",
                                                pdf_standard_expected_list(false),
                                                pdf_pages_found_name(other)
                                            ),
                                        )]);
                                    }
                                }
                            }
                            collected
                        }
                        other => {
                            return Err(vec![SourceDiagnostic::error(
                                span,
                                format!(
                                    "expected {}, found {}",
                                    pdf_standard_expected_list(true),
                                    pdf_pages_found_name(other)
                                ),
                            )]);
                        }
                    };

                    if let Err(conflict) = PdfStandards::new(names.iter().copied()) {
                        return Err(vec![pdf_standards_conflict_diagnostic(
                            span, conflict,
                        )]);
                    }

                    let normalized = match &value {
                        Value::Str(_) => Value::Array(vec![value.clone()]),
                        _ => value.clone(),
                    };
                    *engine.styles =
                        engine.styles.push_custom("format.pdf.standard", normalized);
                }
            }
            return Ok(Value::None);
        }
        if fa.target().to_untyped().text_str() == "par"
            && fa.field().to_untyped().text_str() == "line"
        {
            use crate::entities::layout_types::{Align2D, HAlign};

            for arg in set.args().items() {
                let Arg::Named(named) = arg else {
                    return Err(vec![SourceDiagnostic::error(
                        target_span,
                        "unexpected argument",
                    )]);
                };
                let key = named.name().as_str();
                let span = named.expr().span();
                let value = eval_expr(named.expr(), scopes, ctx, engine)?;
                match key {
                    "numbering" => {
                        if !matches!(&value, Value::Str(_) | Value::Func(_) | Value::None)
                        {
                            return Err(vec![type_mismatch(
                                "string, function, or none",
                                &value,
                                span,
                            )]);
                        }
                    }
                    "number-align" => match &value {
                        Value::Auto => {}
                        Value::Align(Align2D { h: Some(_), v: None }) => {}
                        _ => {
                            return Err(vec![type_mismatch(
                                "horizontal alignment or auto",
                                &value,
                                span,
                            )]);
                        }
                    },
                    "number-margin" => match &value {
                        Value::Align(Align2D {
                            h:
                                Some(
                                    HAlign::Left
                                    | HAlign::Right
                                    | HAlign::Start
                                    | HAlign::End,
                                ),
                            v: None,
                        }) => {}
                        _ => {
                            return Err(vec![type_mismatch(
                                "left, right, start, or end",
                                &value,
                                span,
                            )]);
                        }
                    },
                    "number-clearance" => {
                        if !matches!(&value, Value::Length(_) | Value::Auto) {
                            return Err(vec![type_mismatch(
                                "length or auto",
                                &value,
                                span,
                            )]);
                        }
                    }
                    "numbering-scope" => match &value {
                        Value::Str(scope)
                            if matches!(scope.as_str(), "document" | "page") => {}
                        Value::Str(_) => {
                            return Err(vec![SourceDiagnostic::error(
                                span,
                                "expected \"document\" or \"page\"",
                            )]);
                        }
                        _ => return Err(vec![type_mismatch("string", &value, span)]),
                    },
                    _ => {
                        return Err(vec![SourceDiagnostic::error(
                            named.name().to_untyped().span(),
                            format!("unexpected argument: {key}"),
                        )]);
                    }
                }
                *engine.styles =
                    engine.styles.push_custom(format!("par.line.{key}"), value);
            }
            return Ok(Value::None);
        }
        if fa.target().to_untyped().text_str() == "outline"
            && fa.field().to_untyped().text_str() == "entry"
        {
            for arg in set.args().items() {
                let Arg::Named(named) = arg else {
                    return Err(vec![SourceDiagnostic::error(
                        target_span,
                        "unexpected argument",
                    )]);
                };
                let key = named.name().as_str();
                if key != "fill" {
                    return Err(vec![SourceDiagnostic::error(
                        named.name().to_untyped().span(),
                        format!("unexpected argument: {key}"),
                    )]);
                }
                let value = match eval_expr(named.expr(), scopes, ctx, engine)? {
                    Value::Str(text) => Value::Content(Content::text(text.as_str())),
                    value => value,
                };
                if !matches!(value, Value::Content(_) | Value::None) {
                    return Err(vec![type_mismatch(
                        "content or none",
                        &value,
                        named.expr().span(),
                    )]);
                }
                *engine.styles = engine.styles.push_custom("outline.entry.fill", value);
            }
            return Ok(Value::None);
        }
        if fa.target().to_untyped().text_str() == "math"
            && fa.field().to_untyped().text_str() == "equation"
        {
            for arg in set.args().items() {
                if let Arg::Named(named) = arg {
                    if named.name().as_str() == "block" {
                        let value = eval_expr(named.expr(), scopes, ctx, engine)?;
                        if !matches!(value, Value::Bool(_)) {
                            return Err(vec![type_mismatch(
                                "boolean",
                                &value,
                                named.expr().span(),
                            )]);
                        }
                        *engine.styles =
                            engine.styles.push_custom("equation.block", value);
                    }
                }
            }
            let numbering = set.args().items().find_map(|arg| {
                if let Arg::Named(named) = arg {
                    if named.name().as_str() == "numbering" {
                        // P636: propagar erro de avaliação (variável indefinida,
                        // por exemplo) em vez de descartar com `.ok()`.
                        return Some((
                            named.expr().span(),
                            eval_expr(named.expr(), scopes, ctx, engine),
                        ));
                    }
                }
                None
            });
            match numbering {
                Some((_, Ok(Value::Str(s)))) => {
                    *engine.styles =
                        engine.styles.push_custom("equation.numbering", Value::Str(s));
                }
                Some((_, Ok(Value::None))) => {
                    // Limpa a numeração no escopo (None = ausente).
                    *engine.styles =
                        engine.styles.push_custom("equation.numbering", Value::None);
                }
                Some((_, Ok(Value::Func(f)))) => {
                    *engine.styles =
                        engine.styles.push_custom("equation.numbering", Value::Func(f));
                }
                Some((span, Ok(other))) => {
                    return Err(vec![type_mismatch(
                        "string, function, or none",
                        &other,
                        span,
                    )]);
                }
                Some((_, Err(err))) => return Err(err),
                Option::None => {} // Omitted numbering preserves the current style.
            }
            let number_align = set.args().items().find_map(|arg| {
                if let Arg::Named(named) = arg {
                    if named.name().as_str() == "number-align" {
                        return Some((
                            named.expr().span(),
                            eval_expr(named.expr(), scopes, ctx, engine),
                        ));
                    }
                }
                None
            });
            match number_align {
                Some((span, Ok(value))) => {
                    crate::compiler::stdlib::equation_number_align(&value, span)?;
                    *engine.styles =
                        engine.styles.push_custom("equation.number-align", value);
                }
                Some((_, Err(err))) => return Err(err),
                None => {}
            }
            let supplement = set.args().items().find_map(|arg| {
                if let Arg::Named(named) = arg {
                    if named.name().as_str() == "supplement" {
                        return Some((
                            named.expr().span(),
                            eval_expr(named.expr(), scopes, ctx, engine),
                        ));
                    }
                }
                None
            });
            match supplement {
                Some((span, Ok(value))) => {
                    let value =
                        crate::compiler::stdlib::equation_supplement(&value, span)?;
                    *engine.styles =
                        engine.styles.push_custom("equation.supplement", value);
                }
                Some((_, Err(err))) => return Err(err),
                None => {}
            }
            let alt = set.args().items().find_map(|arg| {
                if let Arg::Named(named) = arg {
                    if named.name().as_str() == "alt" {
                        return Some((
                            named.expr().span(),
                            eval_expr(named.expr(), scopes, ctx, engine),
                        ));
                    }
                }
                None
            });
            match alt {
                Some((span, Ok(value))) => {
                    let value = crate::compiler::stdlib::equation_alt(&value, span)?;
                    *engine.styles = engine.styles.push_custom("equation.alt", value);
                }
                Some((_, Err(err))) => return Err(err),
                None => {}
            }
            return Ok(Value::None);
        }
    }

    // **P1030** — restantes alvos pontuados `math.<elemento>` (`eval.md`
    // §P1030). Tem de vir DEPOIS do braço de `math.equation` acima, que
    // continua a ser o dono de `numbering`.
    if let Expr::FieldAccess(fa) = set.target() {
        if fa.target().to_untyped().text_str() == "math" {
            let elem = fa.field().to_untyped().text_str().to_owned();
            return eval_set_math_rule(&elem, set, scopes, ctx, engine, target_span);
        }
    }

    if target == "document" {
        // **P536** — `#set document(title: ..., author: ..., keywords: ...)`.
        // Extrai os valores, converte arrays para strings separadas por vírgula,
        // e acumula no `EvalContext`. O eval copia isto para o `Module` no final;
        // o pipeline transporta para o exportador PDF (`/Info`).
        fn value_to_eco_string(
            val: &crate::entities::value::Value,
            span: Span,
            allow_array: bool,
        ) -> SourceResult<Option<ecow::EcoString>> {
            match val {
                crate::entities::value::Value::Str(s) => Ok(Some(s.clone())),
                crate::entities::value::Value::Array(arr) if allow_array => {
                    let mut parts = Vec::new();
                    for v in arr.iter() {
                        match v {
                            crate::entities::value::Value::Str(s) => {
                                parts.push(s.as_str())
                            }
                            other => {
                                return Err(vec![type_mismatch("string", other, span)]);
                            }
                        }
                    }
                    if parts.is_empty() {
                        Ok(None)
                    } else {
                        Ok(Some(ecow::EcoString::from(parts.join(", "))))
                    }
                }
                crate::entities::value::Value::None => Ok(None),
                crate::entities::value::Value::Content(content) if !allow_array => {
                    Ok(Some(content.plain_text().into()))
                }
                other => {
                    let expected =
                        if allow_array { "string or array of strings" } else { "string" };
                    Err(vec![type_mismatch(expected, other, span)])
                }
            }
        }

        let args = call_dispatch::eval_args(set.args(), scopes, ctx, engine)?;
        schema::check("document", &args)?;
        for arg in args.occurrence_sequence() {
            {
                let key = arg.name.as_deref().unwrap_or_default();
                let val = arg.value.clone();
                let span = arg.value_span;
                match key {
                    // P637: no vanilla, title é Option<Content> (não array);
                    // author/keywords são OneOrMultiple<EcoString>.
                    "title" => {
                        ctx.document_info.title = value_to_eco_string(&val, span, false)?
                    }
                    "author" => {
                        ctx.document_info.author = value_to_eco_string(&val, span, true)?
                    }
                    "keywords" => {
                        ctx.document_info.keywords =
                            value_to_eco_string(&val, span, true)?
                    }
                    _ => warn_no_effect(engine, "document", &arg, args.span),
                }
            }
        }
        return Ok(Value::None);
    }

    if target_function.as_ref().is_some_and(|function| {
        matches!(function.repr(), crate::entities::func::FuncRepr::NativeWithEngine(native)
            if std::ptr::fn_addr_eq(native.call,
                crate::compiler::stdlib::native_page as fn(_, _, _, _, _, _) -> _))
    }) {
        return eval_set_page(set, scopes, ctx, engine);
    }

    if target == "figure" {
        let args = call_dispatch::eval_args(set.args(), scopes, ctx, engine)?;
        schema::check("figure", &args)?;
        for arg in args.occurrence_sequence() {
            if let Some(name) = arg.name.as_deref() {
                if !matches!(
                    name,
                    "kind" | "supplement" | "numbering" | "placement" | "gap" | "outlined"
                ) {
                    warn_no_effect(engine, "figure", &arg, args.span);
                    continue;
                }
                let value = arg.value.clone();
                let span = arg.value_span;
                match name {
                    "placement" => {
                        crate::compiler::realize::figure::placement_from_value(
                            &value, span,
                        )?;
                    }
                    "kind" => {
                        crate::compiler::realize::figure_kind::kind_from_value(
                            &value, span,
                        )?;
                    }
                    "supplement" => {
                        crate::compiler::realize::figure::supplement_from_value(
                            &value, span,
                        )?;
                        let mut origin =
                            crate::entities::args::Args::positional(Vec::new());
                        origin.span = span;
                        *engine.styles = engine
                            .styles
                            .push_custom("figure.supplement-origin", Value::Args(origin));
                    }
                    "numbering" => {
                        if !matches!(value, Value::Str(_) | Value::Func(_) | Value::None)
                        {
                            return Err(vec![SourceDiagnostic::error(span, format!("expected string, function, or none, found {}", crate::compiler::eval::operators::error_formatting::vanilla_type_name(&value)))]);
                        }
                    }
                    "gap" | "outlined" => {}
                    _ => unreachable!("Figure property filter is closed"),
                }
                *engine.styles =
                    engine.styles.push_custom(format!("figure.{name}"), value);
            }
        }
        return Ok(Value::None);
    }

    if native_target.is_some_and(|call| {
        std::ptr::fn_addr_eq(
            call,
            crate::compiler::stdlib::native_grid_cell as fn(_, _, _, _) -> _,
        )
    }) {
        // Declared cell properties apply when the grid is inserted.
        let args = call_dispatch::eval_args(set.args(), scopes, ctx, engine)?;
        schema::check("grid.cell", &args)?;
        let mut styles = engine.styles.clone();
        for arg in args.occurrence_sequence() {
            match arg.name.as_deref() {
                Some(name @ ("fill" | "align" | "inset" | "stroke")) => {
                    styles = styles.push_custom(format!("grid.cell.{name}"), arg.value);
                }
                _ => warn_no_effect(engine, "grid.cell", &arg, args.span),
            }
        }
        *engine.styles = styles;
        return Ok(Value::None);
    }

    if native_target.is_some_and(|call| {
        std::ptr::fn_addr_eq(
            call,
            crate::compiler::stdlib::native_grid as fn(_, _, _, _) -> _,
        )
    }) {
        // Declared grid properties apply when the grid is inserted.
        let args = call_dispatch::eval_args(set.args(), scopes, ctx, engine)?;
        schema::check("grid", &args)?;
        let mut styles = engine.styles.clone();
        for arg in args.occurrence_sequence() {
            match arg.name.as_deref() {
                Some(name) if crate::compiler::stdlib::GRID_PROPERTIES.contains(&name) => {
                    styles = styles.push_custom(format!("grid.{name}"), arg.value);
                }
                _ => warn_no_effect(engine, "grid", &arg, args.span),
            }
        }
        *engine.styles = styles;
        return Ok(Value::None);
    }

    if native_target.is_some_and(|call| {
        std::ptr::fn_addr_eq(
            call,
            crate::compiler::stdlib::native_table as fn(_, _, _, _) -> _,
        )
    }) {
        let args = call_dispatch::eval_args(set.args(), scopes, ctx, engine)?;
        schema::check("table", &args)?;
        let mut styles = engine.styles.clone();
        for arg in args.occurrence_sequence() {
            match arg.name.as_deref() {
                Some("align") => {
                    crate::compiler::stdlib::table_alignment(&arg.value, arg.value_span)?;
                    styles = styles.push_custom("table.align", arg.value);
                }
                Some("numbering") => {
                    if !matches!(arg.value, Value::Str(_) | Value::None) {
                        return Err(vec![type_mismatch(
                            "string or none",
                            &arg.value,
                            arg.value_span,
                        )]);
                    }
                    styles = styles.push_custom("table.numbering", arg.value);
                }
                Some(name @ ("gutter" | "column-gutter" | "row-gutter")) => {
                    crate::compiler::stdlib::extract_gutters(&arg.value, arg.value_span)?;
                    styles = styles.push_custom(format!("table.{name}"), arg.value);
                }
                Some(name @ ("fill" | "stroke" | "inset"))
                    if matches!(arg.value, Value::Array(_) | Value::Func(_)) =>
                {
                    styles = styles.push_custom(format!("table.{name}"), arg.value);
                }
                Some(name @ ("columns" | "rows" | "fill" | "stroke" | "inset")) => {
                    let key = format!("table.{name}");
                    match crate::compiler::stdlib::declare_table(
                        name,
                        &arg.value,
                        styles.custom(&key),
                    ) {
                        Some(value) => styles = styles.push_custom(key, value),
                        None => warn_no_effect(engine, "table", &arg, args.span),
                    }
                }
                _ => warn_no_effect(engine, "table", &arg, args.span),
            }
        }
        *engine.styles = styles;
        return Ok(Value::None);
    }

    if native_target.is_some_and(|call| {
        std::ptr::fn_addr_eq(
            call,
            crate::compiler::stdlib::native_par as fn(_, _, _, _) -> _,
        )
    }) {
        // Passo 133: target `par` activado sem arms concretos.
        // Passo 134: arm `leading` migrado de `text` para `par`
        // (paridade ADR-0033; resolve divergência temporal do 128).
        // Outras propriedades (justify, first-line-indent, etc.)
        // continuam no fallback até serem activadas on-demand.
        // F-5b fatia 2 (P373): `leading` migra de `StyleDelta` tipado para o canal
        // `custom` `"par.leading"` (morph-transparente, transportado). O layout
        // (merge arm) decodifica de volta.
        let args = call_dispatch::eval_args(set.args(), scopes, ctx, engine)?;
        for arg in args.occurrence_sequence() {
            schema::check("par", &single(&args, &arg))?;
            {
                let key = arg.name.as_deref().unwrap_or_default().to_owned();
                let val = arg.value.clone();
                if key == "hanging-indent" && !matches!(&val, Value::Length(_)) {
                    return Err(vec![expected_length_error(&val, arg.value_span)]);
                }
                match key.as_str() {
                    "hanging-indent" => {
                        if let Value::Length(length) = val {
                            let prior = matches!(
                                engine.styles.custom("eval.par.hanging-boundary"),
                                Some(Value::Bool(true))
                            );
                            *engine.styles = engine
                                .styles
                                .push_custom("par.hanging-indent", Value::Length(length))
                                .push_custom(
                                    "eval.par.hanging-boundary",
                                    Value::Bool(!prior),
                                );
                        }
                    }
                    "leading" => {
                        if let Value::Length(l) = val {
                            *engine.styles = engine
                                .styles
                                .push_custom("par.leading", Value::Length(l));
                        }
                    }
                    "spacing" => {
                        if let Value::Length(l) = val {
                            *engine.styles = engine
                                .styles
                                .push_custom("par.spacing", Value::Length(l));
                        }
                    }
                    "justify" => match val {
                        Value::Bool(b) => {
                            *engine.styles =
                                engine.styles.push_custom("par.justify", Value::Bool(b));
                            if b {
                                engine.sink.warn_note(arg.value_span,
                                    "par: seleção global tem suporte parcial",
                                    "seleção global certificada para palavras latinas de estilo e política uniformes em largura constante; demais casos mantêm seleção incremental");
                            }
                        }
                        other => {
                            return Err(vec![break_policy_error(
                                "expected boolean",
                                &other,
                                arg.value_span,
                            )])
                        }
                    },
                    "linebreaks" => {
                        let expected = "expected \"simple\", \"optimized\", or auto";
                        match &val {
                            Value::Auto => {}
                            Value::Str(name)
                                if matches!(name.as_str(), "simple" | "optimized") => {}
                            Value::Str(_) => {
                                return Err(vec![SourceDiagnostic::error(
                                    arg.value_span,
                                    expected,
                                )])
                            }
                            other => {
                                return Err(vec![break_policy_error(
                                    expected,
                                    other,
                                    arg.value_span,
                                )])
                            }
                        }
                        *engine.styles = engine.styles.push_custom("par.linebreaks", val);
                    }
                    _ => {
                        warn_no_effect(engine, "par", &arg, args.span);
                    }
                }
            }
        }
        return Ok(Value::None);
    }

    if target == "smartquote" {
        let args = call_dispatch::eval_args(set.args(), scopes, ctx, engine)?;
        for arg in args.occurrence_sequence() {
            if let Some(key) = arg.name.as_deref() {
                let val = arg.value.clone();
                let span = arg.value_span;
                match key {
                    "double" | "enabled" => match val {
                        Value::Bool(b) => {
                            *engine.styles = engine
                                .styles
                                .push_custom(format!("smartquote.{key}"), Value::Bool(b));
                        }
                        other => {
                            return Err(vec![type_mismatch("bool", &other, span)]);
                        }
                    },
                    "alternative" => match val {
                        Value::Bool(value) => {
                            *engine.styles = engine.styles.push_custom(
                                "smartquote.alternative",
                                Value::Bool(value),
                            );
                        }
                        other => return Err(vec![type_mismatch("bool", &other, span)]),
                    },
                    "quotes" => {
                        crate::compiler::lang::quotes::parse_smartquote_quotes(
                            &val, span,
                        )?;
                        *engine.styles =
                            engine.styles.push_custom("smartquote.quotes", val);
                    }
                    _ => {
                        schema::check("smartquote", &single(&args, &arg))?;
                        warn_no_effect(engine, "smartquote", &arg, args.span);
                    }
                }
            }
        }
        return Ok(Value::None);
    }

    // F-item3 (P368, `f_fronteira_e1.md` §3a.11): `#set <elemento-de-usuário>(prop:)`
    // pelo mapa aberto. Se o `target` resolve em `scopes` a um `Func::element`
    // (elemento de usuário registrado), em vez do warn, empurra `("<kind>.<prop>",
    // Value)` no canal `custom` da chain — transparente à morfologia
    // (`is_semantically_empty` ignora o custom, P366). O elemento lê pela chain no
    // layout (precedência: construído explícito > chain > default). Aditivo: os
    // `#set` nativos (acima) não mudam.
    let is_user_elem = matches!(
        scopes.get(&target),
        Some(Value::Func(f)) if f.element_name().is_some()
    );
    if is_user_elem {
        for arg in set.args().items() {
            if let Arg::Named(named) = arg {
                let key = format!("{}.{}", target, named.name().as_str());
                let val = eval_expr(named.expr(), scopes, ctx, engine)?;
                *engine.styles = engine.styles.push_custom(key, val);
            }
        }
        return Ok(Value::None);
    }

    if target != "text" {
        let args = call_dispatch::eval_args(set.args(), scopes, ctx, engine)?;
        let Some(element) = element else {
            let (msg, hint) = unsupported_target_warn(&target);
            engine.sink.warn_note(target_span, &msg, &hint);
            return Ok(Value::None);
        };
        schema::check(element, &args)?;
        let mut styles = engine.styles.clone();
        for arg in args.occurrence_sequence() {
            let name = arg.name.as_deref().unwrap_or_default();
            let declared = if crate::compiler::stdlib::list_like::kind_of(element)
                .is_some()
            {
                let span = arg.value_span.or(arg.span).or(args.span);
                let value =
                    crate::compiler::stdlib::list_like::admit(name, &arg.value, span)?;
                Some(vec![(format!("{element}.{name}"), value)])
            } else if element == "box" {
                let key = format!("box.{name}");
                crate::compiler::stdlib::declare_box(
                    name,
                    &arg.value,
                    styles.custom(&key),
                )
                .map(|value| vec![(key, value)])
            } else if let Some(values) =
                crate::compiler::stdlib::declare_layout(element, name, &arg.value)
            {
                Some(values)
            } else {
                crate::compiler::stdlib::shape_frame::declare(
                    element,
                    name,
                    &arg.value,
                    &|key| styles.custom(key).cloned(),
                )
            };
            match declared {
                Some(values) => {
                    for (key, value) in values {
                        styles = styles.push_custom(key, value);
                    }
                }
                None => warn_no_effect(engine, element, &arg, args.span),
            }
        }
        *engine.styles = styles;
        return Ok(Value::None);
    }

    eval_set_text(set, scopes, ctx, engine)
}

fn not_an_element(set: &SetRule<'_>) -> Vec<SourceDiagnostic> {
    vec![SourceDiagnostic::error(
        set.target().span(),
        "only element functions can be used in set rules",
    )]
}

/// Uma ocorrência isolada, para conferir na ordem dos efeitos.
fn single(args: &Args, arg: &crate::entities::args::ArgOccurrence) -> Args {
    Args::from_occurrences(args.span, vec![arg.clone()])
}

fn warn_no_effect(
    engine: &mut Engine<'_>,
    element: &str,
    arg: &crate::entities::args::ArgOccurrence,
    span: Span,
) {
    let property = arg
        .name
        .as_deref()
        .map_or_else(|| element.to_owned(), |name| format!("{element}.{name}"));
    engine.sink.warn_note(
        arg.span.or(span),
        &format!("set: {property} ainda não tem efeito"),
        "a declaração foi aceita e será ignorada",
    );
}

#[cfg(test)]
mod v16_c_structural_tests {

    use crate::contracts::world::World;
    use crate::entities::world_types::{
        Bytes, Datetime, FileError, FileResult, Font, Library,
    };
    use crate::entities::{file_id::FileId, font_book::FontBook, source::Source};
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
            Err(FileError::NotFound)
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
        fn include_source(&self, _: FileId, _: &str) -> Result<Source, String> {
            panic!("refused include accessed World")
        }
        fn include_path(
            &self,
            _: &crate::entities::path::RootedPath,
        ) -> Result<Source, String> {
            panic!("refused include accessed World")
        }
    }

    #[test]
    fn v16_c_set_pure_path_resolution_and_false_condition_order() {
        for text in [
            "#set missing(panic(\"argument executed\")) if false",
            "#set missing.field(panic(\"argument executed\")) if false",
        ] {
            let world = TestWorld::new(text);
            crate::compiler::eval::tests::eval_for_test(&world, &world.source).unwrap();
        }
        for text in [
            "#set missing(panic(\"argument executed\"))",
            "#set std.__missing(panic(\"argument executed\"))",
        ] {
            let world = TestWorld::new(text);
            let errors =
                crate::compiler::eval::tests::eval_for_test(&world, &world.source)
                    .unwrap_err();
            assert!(!errors[0].message.contains("argument executed"));
            assert!(errors[0].described().contains("missing"));
        }
        let world = TestWorld::new("#let p=page\n#set p(width:120pt)\nOK");
        crate::compiler::eval::tests::eval_for_test(&world, &world.source).unwrap();
    }

    #[test]
    fn r12_entry_set_rejects_wrong_types_and_unknown_or_positional_arguments() {
        for (args, expected) in [
            ("indent:1", "expected length, found integer"),
            ("gap:\"bad\"", "expected length, found string"),
            ("wrong:1pt", "unexpected argument: wrong"),
            ("[X]", "unexpected argument"),
        ] {
            let world = TestWorld::new(&format!("#set footnote.entry({args})\nOK"));
            let errors =
                crate::compiler::eval::tests::eval_for_test(&world, &world.source)
                    .unwrap_err();
            assert_eq!(errors[0].message, expected);
        }
    }
    #[test]
    fn footnote_columns_set_retains_lexical_pattern() {
        use crate::entities::{content::Content, style_chain::StyleChain, value::Value};
        let w = TestWorld::new("#let f=footnote\n#set f(numbering:\"a\")\nH#f[NOTE]");
        let m = crate::compiler::eval::tests::eval_for_test(&w, &w.source).unwrap();
        let mut found = false;
        m.content().expect("ordinary test module has content").visit_content_static(&mut |c| {
            if let Content::Styled(styled) = c {
                let chain = StyleChain::default_chain().push_styles(&styled.styles);
                found |= matches!(chain.custom("footnote.numbering"), Some(Value::Str(s)) if s.as_str()=="a");
            }
            true
        });
        assert!(found, "native alias set must retain its lexical pattern");
    }
}

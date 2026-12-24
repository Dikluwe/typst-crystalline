//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/eval/rules/apply.md
//! @prompt-hash 26fad6ee
//! @layer L1
//! @updated 2026-10-07
//!
//! Comportamento de `eval/rules::apply`.

use super::*;

/// Aplica as show rules activas ao Content (Passo 70 — DEBT-23 encerrado).
///
/// NodeKind rules: única travessia `map_content` para todas as regras (O(N)).
/// Dentro da closure, itera o snapshot de regras e salta as que estão em
/// `active_guards` (anti-recursão por rule ID — DEBT-20 encerrado).
///
/// Text rules: aplicadas separadamente via `map_text` após a travessia principal.
pub(crate) fn apply_show_rules(
    content: Content,
    rules: &[ShowRule],
    ctx: &mut EvalContext,
    engine: &mut Engine<'_>,
) -> SourceResult<Content> {
    apply_show_rules_inner(content, rules, ctx, engine, false, &mut false, false)
}

pub(crate) fn apply_show_rules_root(
    content: Content,
    rules: &[ShowRule],
    ctx: &mut EvalContext,
    engine: &mut Engine<'_>,
) -> SourceResult<Content> {
    apply_show_rules_inner(content, rules, ctx, engine, true, &mut false, false)
}

pub(crate) fn apply_cell_rules_root(
    content: Content,
    rules: &[ShowRule],
    ctx: &mut EvalContext,
    engine: &mut Engine<'_>,
) -> SourceResult<(Content, bool)> {
    let mut applied = false;
    let product =
        apply_show_rules_inner(content, rules, ctx, engine, true, &mut applied, false)?;
    Ok((product, applied))
}

/// The Sequence owner protects the argument and revisits the emitted product.
pub(crate) fn apply_sequence_rule_once(
    content: Content,
    rule: &ShowRule,
    ctx: &mut EvalContext,
    engine: &mut Engine<'_>,
) -> SourceResult<Content> {
    apply_show_rules_inner(
        content,
        std::slice::from_ref(rule),
        ctx,
        engine,
        true,
        &mut false,
        true,
    )
}

fn apply_show_rules_inner(
    mut content: Content,
    rules: &[ShowRule],
    ctx: &mut EvalContext,
    engine: &mut Engine<'_>,
    root_only: bool,
    cell_applied: &mut bool,
    single_step: bool,
) -> SourceResult<Content> {
    if rules.is_empty() {
        return Ok(content);
    }

    if ctx.defer_show_rules {
        ctx.has_deferred_show_rules = true;
        return Ok(Content::ShowRecipe(Arc::new(
            crate::entities::content::ShowRecipeContent {
                body: content,
                textual: false,
                context_id_floor: ctx.next_context_id,
                rules: Arc::from(rules),
                styles: super::textual::capture_styles(
                    engine.styles,
                    engine.show_rules,
                    ctx,
                    engine.current_file,
                ),
                guards: engine.active_guards.clone(),
                file: engine.current_file,
            },
        )));
    }

    if ctx.realizing_show_rules {
        for rule in rules {
            ctx.next_rule_id = ctx.next_rule_id.max(rule.id.saturating_add(1));
        }
    }

    // P394: scope vazio para apply_func; closures de show-rule usam captured
    // scope como parent, e nativas comuns não usam scopes.
    let mut scopes = Scopes::new(None);

    // Limite de aninhamento vanilla (MAX_SHOW_RULE_DEPTH = 64) —
    // paridade com `typst-realize/src/lib.rs:402` (ADR-0033).
    // Pago parcial do DEBT-45 no Passo 93.
    route_check_show_depth(engine.route)?;

    // P863: se há regras sobre parágrafos, realizar os parágrafos antes de
    // aplicar as show rules. A geometria continua no consumer do parágrafo.
    let has_par_rule = rules
        .iter()
        .any(|r| super::selector_matching::is_par_rule(&r.selector));
    if has_par_rule {
        content = realize_paragraphs(content);
    }

    // Separar regras por tipo para travessias distintas. Lote F-3 inc-2: as
    // regras de **kind dinâmico** (`#show callout:`) viajam pela MESMA travessia
    // que as NodeKind — mesmo `apply_all`, mesma ordem, mesmo guard por `RuleId`.
    let has_node_rules =
        rules.iter().any(|r| selector_matching::is_node_rule(&r.selector));

    if has_node_rules {
        // Única travessia para todas as NodeKind + DynKind rules, incluindo
        // Where com base node-like (P417).
        let node_rules: Vec<ShowRule> = rules
            .iter()
            .filter(|r| selector_matching::is_node_rule(&r.selector))
            .cloned()
            .collect();

        let completed_visuals = if ctx.realizing_show_rules {
            completed_visual_locations(&content)
        } else {
            std::collections::HashSet::new()
        };
        let mut apply_all = |node: &Content| -> SourceResult<Option<Content>> {
            if !root_only
                && matches!(node,Content::TableCell(c) if c.resolved.is_some() || c.standalone.is_some())
            {
                return Ok(None);
            }
            if ctx.realizing_show_rules {
                if matches!(node, Content::Realized(_))
                    || matches!(node, Content::Located(e) if completed_visuals.contains(&e.location))
                {
                    return Ok(None);
                }
                if crate::compiler::introspect::extract_payload::extract_payload(node)
                    .is_some()
                {
                    return realize_occurrence(node, &node_rules, ctx, engine, root_only);
                }
            }
            // P348 (modelo α, ADR-0107): a element rule cujo output **re-casa** é
            // **revisitada** até **ponto-fixo morfológico** — o loop re-alimenta o
            // output no mesmo conjunto de regras e para quando a regra é um **no-op
            // morfológico** (`morph_canon(out) == morph_canon(work)`, o `==` do P345).
            // Recursão **não-convergente** (ciclo / divergente) é cortada pelo **teto**
            // backstop (`MAX_SHOW_RULE_DEPTH`, mecânica) e vira erro com a mensagem base
            // do vanilla. O `active_guards` continua a impedir a recursão **durante** a
            // chamada do recipe (criação aninhada); a revisitação é este loop, após o
            // recipe devolver. Divergência consciente vs vanilla (P347d/ADR-0107):
            // `#show heading: it => [= Z]` **converge para "Z"** (ponto-fixo) onde o
            // vanilla erra — o vanilla termina por identidade de instância (mecânica,
            // GEROU em P347b/c), o cristalino por morfologia.
            // P348 (modelo α, ADR-0107): a element rule cujo output **re-casa** é
            // **revisitada** até **ponto-fixo morfológico**. O loop α vive agora em
            // `compiler/eval/show_rule_termination.rs` (Passo 1009), que acrescenta
            // detecção de ciclos por histórico de formas canónicas.
            let owned;
            let node = if ctx.realizing_show_rules
                && crate::compiler::introspect::extract_payload::extract_payload(node)
                    .is_some()
            {
                owned = crate::compiler::realize::locate(node.clone(), ctx);
                &owned
            } else {
                node
            };
            let full_error = ctx.full_error;
            let mut apply_one = |work: &Content| -> SourceResult<
                Option<(Content, crate::entities::show::RuleId)>,
            > {
                for rule in node_rules.iter().rev() {
                    // Saltar se esta regra está em execução (anti-recursão na criação
                    // aninhada — Lote F-3 inc-2; guard por `RuleId`, vale p/ DynKind).
                    let guarded = if let Content::TableCell(c) = work {
                        if c.stage().is_some() {
                            c.guards().contains(&rule.id)
                        } else {
                            engine.active_guards.contains(&rule.id)
                        }
                    } else if let Content::Terms(e) = work {
                        e.guards.contains(&rule.id)
                    } else {
                        engine.active_guards.contains(&rule.id)
                    };
                    if guarded {
                        continue;
                    }

                    // Show-set (P352): NÃO consome o passe de func — é tratado após o
                    // loop α (embrulha o nó em `Content::Styled`). Saltado aqui.
                    if matches!(rule.transform, Transformation::Style(_)) {
                        continue;
                    }

                    if !selector_matching::selector_matches(work, &rule.selector) {
                        continue;
                    }

                    match &rule.transform {
                        Transformation::Func(func) => {
                            let argument = if let Content::TableCell(c) = work {
                                if c.stage().is_some() {
                                    Content::TableCell(Arc::new(c.guarded(rule.id)))
                                } else {
                                    work.clone()
                                }
                            } else if let Content::Terms(e) = work {
                                let mut guarded = e.as_ref().clone();
                                guarded.guards.push(rule.id);
                                Content::Terms(Arc::new(guarded))
                            } else {
                                work.clone()
                            };
                            let mut argument = crate::compiler::realize::reference_supplements::preserve_origin(&argument, engine.styles);
                            let mut instance = None;
                            if root_only {
                                let fresh = argument.fresh_instance();
                                if fresh.instance().is_some()
                                    && fresh.instance() != argument.instance()
                                    && !matches!(
                                        fresh.source_body(),
                                        Content::Located(_)
                                            | Content::TableCell(_)
                                            | Content::Terms(_)
                                    )
                                {
                                    instance = fresh.instance();
                                    argument = fresh;
                                }
                            }
                            let args = Args::positional(vec![Value::Content(argument)]);
                            engine.active_guards.push(rule.id);
                            let old_defer = ctx.defer_show_rules;
                            if root_only
                                || single_step
                                || matches!(work,Content::TableCell(c) if c.stage().is_some())
                            {
                                ctx.defer_show_rules = true;
                            }
                            let call_result =
                                call_show_recipe(func, args, &mut scopes, ctx, engine);
                            ctx.defer_show_rules = old_defer;
                            engine.active_guards.pop();
                            let mut produced = show_result(call_result?);
                            if let Some(instance) = instance {
                                ctx.recipe_instance_rules.push(rule.id);
                                produced = crate::compiler::realize::guard_instance(
                                    &produced, instance, rule.id,
                                )?;
                            }
                            return Ok(Some((produced, rule.id)));
                        }
                        Transformation::Content(c) => {
                            return Ok(Some((c.clone(), rule.id)));
                        }
                        Transformation::Str(text) => {
                            return Ok(Some((Content::text(text.as_str()), rule.id)));
                        }
                        // Saltado acima; inalcançável.
                        Transformation::Style(_) => continue,
                    }
                }
                Ok(None)
            };
            let (mut work, applied) = if single_step {
                match apply_one(node)? {
                    Some((product, _)) => (product, true),
                    None => (node.clone(), false),
                }
            } else {
                show_rule_termination::run_show_rule_loop(
                    node.clone(),
                    &mut apply_one,
                    crate::entities::world_types::Route::MAX_SHOW_RULE_DEPTH,
                    full_error,
                )?
            };

            *cell_applied |= applied;

            // Show-set (P352/P356, S5): embrulha o output no `Styles` das regras
            // **show-set** que casam o **ELEMENTO** — o nó **original** que entrou na
            // realização (`node`), NÃO o `work` pós-func. **NÃO consome o passe** —
            // espelha `map.apply(transform); continue` do vanilla
            // (`typst-realize/src/lib.rs:458-464` / `styles.rs:504`).
            //
            // **Ordem show-set-vs-func (P356, paridade `lib.rs:341,357`).** O vanilla
            // dobra a show-set na chain (`map`) e aplica a func **sob** `chained =
            // styles.chain(&map)`. Casar contra `node` (o elemento) e embrulhar o
            // `work` (o output da func) reproduz isso: a show-set fica ativa quando a
            // func realiza. Casar contra `work` (pós-func) — o bug que isto conserta —
            // perdia a show-set (o output da func não casa o seletor do elemento).
            // Sem func, `work == node` → idêntico ao P352 (show-set-só e múltiplos
            // show-set por `collapse`). O confinamento vem do `Content::Styled`
            // (fatia 1, `f_fronteira_e1.md §3a.8`). `collapse` resolve top-wins.
            let mut set_chain = StyleChain::empty();
            let mut any_set = false;
            for rule in &node_rules {
                if let Transformation::Style(styles) = &rule.transform {
                    let guarded = if let Content::Terms(e) = node {
                        e.guards.contains(&rule.id)
                    } else {
                        engine.active_guards.contains(&rule.id)
                    };
                    if guarded {
                        continue;
                    }
                    if selector_matching::selector_matches(node, &rule.selector) {
                        set_chain = crate::entities::elements::table_cell::TableCellProperties::chain_styles(&set_chain, styles);
                        any_set = true;
                    }
                }
            }
            let mut wrapped = false;
            let mut raw_overrides = Styles::default();
            if any_set {
                let mut delta = set_chain.collapse();
                mark_heading_show_set(&mut delta, node, &work);
                mark_bibliography_hanging(&mut delta, node, &work);
                work = release_title_numbering(work, &delta);
                raw_overrides = raw_show_set_overrides(&delta);
                if !delta.is_empty() {
                    work = Content::styled(Box::new(work), Styles::from_delta(delta));
                    wrapped = true;
                }
            }

            if applied || wrapped {
                if let Content::Raw(raw) = node {
                    work = with_raw_defaults(work, raw_overrides, raw.block);
                }
                work = with_equation_font_scope(work, node);
                if ctx.realizing_show_rules
                    && crate::compiler::introspect::extract_payload::extract_payload(node)
                        .is_some()
                {
                    Ok(Some(Content::Realized(Arc::new(
                        crate::entities::content::RealizedContent {
                            original: node.clone(),
                            visual: work,
                        },
                    ))))
                } else {
                    Ok(Some(work))
                }
            } else {
                Ok(None)
            }
        };

        content = if root_only {
            apply_all(&content)?.unwrap_or(content)
        } else {
            content.map_content(&mut apply_all)?
        };
    }

    if root_only {
        return Ok(content);
    }

    // Regex rules (P393) — aplicadas a nós de texto que casam.
    // Última-declarada vence (consistente com NodeKind). Transformações
    // Func/Content/Str são suportadas; Style foi rejeitado em parse.
    let regex_rules: Vec<ShowRule> = rules
        .iter()
        .filter(|r| matches!(r.selector, Selector::Regex(_)))
        .cloned()
        .collect();

    if !regex_rules.is_empty() {
        let mut apply_regex = |node: &Content| -> SourceResult<Option<Content>> {
            let Content::Text(text) = node else {
                return Ok(None);
            };
            for rule in regex_rules.iter().rev() {
                if engine.active_guards.contains(&rule.id) {
                    continue;
                }
                let Selector::Regex(re) = &rule.selector else { continue };
                let produced = match &rule.transform {
                    Transformation::Func(func) => {
                        selector_matching::splice_regex_rule_matches(
                            text.as_str(),
                            re,
                            |matched| {
                                let args = Args::positional(vec![Value::Content(
                                    Content::text(matched),
                                )]);
                                engine.active_guards.push(rule.id);
                                let call_result = call_show_recipe(
                                    func,
                                    args,
                                    &mut scopes,
                                    ctx,
                                    engine,
                                );
                                engine.active_guards.pop();
                                Ok(show_result(call_result?))
                            },
                        )?
                    }
                    Transformation::Content(c) => {
                        selector_matching::splice_regex_rule_matches(
                            text.as_str(),
                            re,
                            |_| Ok(c.clone()),
                        )?
                    }
                    Transformation::Str(s) => {
                        selector_matching::splice_regex_rule_matches(
                            text.as_str(),
                            re,
                            |_| Ok(Content::text(s.as_str())),
                        )?
                    }
                    Transformation::Style(_) => continue,
                };
                if produced.is_some() {
                    return Ok(produced);
                }
            }
            Ok(None)
        };
        content = content.map_content(&mut apply_regex)?;
    }

    // Text rules — P790: `Str` via `map_text` (comportamento pré-existente);
    // `Content`/`Func` por splice em `map_content` — o `Content::Text` é
    // fatiado nas ocorrências do padrão e o replacement é emendado entre as
    // fatias (paridade vanilla `visit_regex_match`; `map_content` não
    // reentra no nó substituído, logo o output não é re-varrido pela mesma
    // regra — equivalente à `Revocation` do vanilla). Match por nó de texto
    // individual (cross-node: scope-out registado no L0, eval.md §P790).
    for rule in rules {
        let Selector::Text(pattern) = &rule.selector else { continue };
        match &rule.transform {
            Transformation::Str(s) => {
                let replacement = s.to_string();
                let mut do_replace =
                    |text: &str| text.replace(pattern.as_str(), &replacement);
                content = content.map_text(&mut do_replace);
            }
            Transformation::Content(replacement) => {
                let mut apply_text = |node: &Content| -> SourceResult<Option<Content>> {
                    let Content::Text(text) = node else { return Ok(None) };
                    selector_matching::splice_text_rule_matches(
                        text.as_str(),
                        pattern,
                        |_| Ok(replacement.clone()),
                    )
                };
                content = content.map_content(&mut apply_text)?;
            }
            Transformation::Func(func) => {
                let mut apply_text = |node: &Content| -> SourceResult<Option<Content>> {
                    let Content::Text(text) = node else { return Ok(None) };
                    selector_matching::splice_text_rule_matches(
                        text.as_str(),
                        pattern,
                        |matched| {
                            let args = Args::positional(vec![Value::Content(
                                Content::text(matched),
                            )]);
                            engine.active_guards.push(rule.id);
                            let call_result =
                                call_show_recipe(func, args, &mut scopes, ctx, engine);
                            engine.active_guards.pop();
                            Ok(show_result(call_result?))
                        },
                    )
                };
                content = content.map_content(&mut apply_text)?;
            }
            Transformation::Style(_) => {
                // Rejeitado em `eval_show_rule` para `Selector::Text` —
                // inalcançável (show-set é sobre elementos).
            }
        }
    }

    Ok(content)
}

/// Preserve only an override actually matched to this bibliography occurrence.
fn mark_bibliography_hanging(
    delta: &mut crate::entities::style_chain::StyleDelta,
    original: &Content,
    visual: &Content,
) {
    fn bibliography(mut c: &Content) -> bool {
        loop {
            c = c.source_body();
            if let Content::Located(e) = c {
                c = &e.body;
            } else if let Content::Realized(e) = c {
                c = &e.visual;
            } else {
                return matches!(c, Content::Bibliography(_));
            }
        }
    }
    if bibliography(original) && bibliography(visual) {
        let value = delta.custom.iter().rev().find_map(|(key, value)| {
            if key.as_str() == "par.hanging-indent" {
                if let Value::Length(length) = value {
                    Some(*length)
                } else {
                    None
                }
            } else {
                None
            }
        });
        if let Some(length) = value {
            delta
                .custom
                .push(("bibliography.hanging-override".into(), Value::Length(length)));
        }
    }
}

fn release_title_numbering(
    visual: Content,
    delta: &crate::entities::style_chain::StyleDelta,
) -> Content {
    if !delta
        .custom
        .iter()
        .any(|(key, _)| key.as_str() == "heading.numbering")
    {
        return visual;
    }
    if let Content::Source(source) = &visual {
        return release_title_numbering(source.body.clone(), delta)
            .with_source_span(source.span);
    }
    if let Content::Located(located) = &visual {
        return Content::Located(Arc::new(crate::entities::content::LocatedContent {
            location: located.location,
            body: release_title_numbering(located.body.clone(), delta),
        }));
    }
    let Content::Bibliography(bibliography) = &visual else { return visual };
    let Some(Content::Styled(title)) = &bibliography.title else { return visual };
    let own = Styles::new().push_custom("heading.numbering", Value::Bool(false));
    if title.styles != own {
        return visual;
    }
    Content::Bibliography(Arc::new(
        crate::entities::elements::bibliography::BibliographyElem {
            title: Some(title.body.clone()),
            ..bibliography.as_ref().clone()
        },
    ))
}

/// Productive locatables retain their identity across aliases. The legacy
/// morphology loop above remains available for its separate evaluation path.
fn mark_heading_show_set(
    delta: &mut crate::entities::style_chain::StyleDelta,
    original: &Content,
    visual: &Content,
) {
    fn is_heading(mut content: &Content) -> bool {
        loop {
            content = content.source_body();
            if let Content::Located(located) = content {
                content = &located.body;
            } else {
                return matches!(content, Content::Heading(_));
            }
        }
    }
    if is_heading(original) && is_heading(visual) {
        let own: Vec<_> = delta
            .custom
            .iter()
            .filter(|(key, _)| {
                matches!(key.as_str(), "block.above" | "block.below" | "block.spacing")
            })
            .map(|(key, value)| (format!("heading.{key}").into(), value.clone()))
            .collect();
        delta.custom.extend(own);
    }
    if is_heading(original)
        && is_heading(visual)
        && (delta.size.is_some()
            || delta.custom.iter().any(|(key, value)| {
                key.as_str() == "text.size" && matches!(value, Value::Length(_))
            }))
    {
        delta.custom.push(("heading.show-set-size".into(), Value::Bool(true)));
    }
}

/// Show-set properties a raw's own defaults must not override.
fn raw_show_set_overrides(delta: &crate::entities::style_chain::StyleDelta) -> Styles {
    let mut raw_overrides = Styles::default();
    for (key, value) in &delta.custom {
        if key.as_str() == "text.size" {
            raw_overrides = raw_overrides.push_custom("raw.block.size", value.clone());
        } else if matches!(key.as_str(), "block.above" | "block.below" | "block.spacing")
        {
            raw_overrides = raw_overrides.push_custom(key.clone(), value.clone());
        }
    }
    if let Some(size) = delta.size {
        raw_overrides = raw_overrides.push_custom("raw.block.size", Value::Length(size));
    }
    raw_overrides
}

/// Marks, outside the product of an equation's show rules, where the font
/// and weight declared for that equation begin.
fn with_equation_font_scope(work: Content, original: &Content) -> Content {
    let mut content = original;
    loop {
        content = content.source_body();
        if let Content::Located(located) = content {
            content = &located.body;
        } else {
            break;
        }
    }
    if !matches!(content, Content::Equation(_)) {
        return work;
    }
    Content::styled(
        Box::new(work),
        Styles::default().push_custom(
            crate::compiler::layout::EQUATION_FONT_SCOPE_KEY,
            Value::Bool(true),
        ),
    )
}

/// Places a raw's defaults outside the show product, beneath its show-set.
fn with_raw_defaults(work: Content, raw_overrides: Styles, block: bool) -> Content {
    let defaults = raw_overrides
        .push_custom("raw.defaults", Value::Bool(true))
        .push_custom("raw.block", Value::Bool(block));
    Content::styled(Box::new(work), defaults)
}

fn prepared_argument(
    node: &Content,
    label: Option<&crate::entities::label::Label>,
    styles: &StyleChain,
) -> Value {
    let Content::Located(located) = node.source_body() else {
        return Value::Content(node.clone());
    };
    let element = located.body.source_body();
    let mut fields: indexmap::IndexMap<EcoString, Value, rustc_hash::FxBuildHasher> =
        if let Content::Heading(heading) = element {
            return Value::LocatedContent(
                crate::entities::value::IntrospectedContent::new(
                    node.clone(),
                    Some(crate::compiler::introspect::heading::snapshot_fields(
                        heading, styles, label,
                    )),
                ),
                located.location,
            );
        } else if crate::compiler::realize::figure::is_figure(element) {
            let mut chained = styles.clone();
            let mut figure = element;
            while let Content::Styled(styled) = figure {
                chained = crate::entities::elements::table_cell::TableCellProperties::chain_styles(
                    &chained,
                    &styled.styles,
                );
                figure = styled.body.source_body();
            }
            let Content::Figure(figure) = figure else {
                return Value::Content(node.clone());
            };
            match crate::compiler::realize::figure::synthesized_fields(
                figure, &chained, label,
            ) {
                Some(fields) => {
                    return Value::LocatedContent(
                        crate::entities::value::IntrospectedContent::new(
                            node.clone(),
                            Some(fields),
                        ),
                        located.location,
                    )
                }
                None => return Value::Content(node.clone()),
            }
        } else if let Content::Raw(raw) = element {
            prepared_raw_fields(raw, styles).into_iter().collect()
        } else if let Some(table) =
            crate::compiler::stdlib::prepared_table_fields(element, styles)
        {
            table.into_iter().map(|(name, value)| (name.into(), value)).collect()
        } else {
            return Value::Content(
                crate::compiler::realize::reference_supplements::preserve_origin(
                    node, styles,
                ),
            );
        };
    if let Some(label) = label {
        fields.insert("label".into(), Value::Label(label.clone()));
    }
    Value::LocatedContent(
        crate::entities::value::IntrospectedContent::new(node.clone(), Some(fields)),
        located.location,
    )
}

pub(in crate::compiler) fn prepared_raw_fields(
    raw: &crate::entities::elements::raw::RawElem,
    styles: &StyleChain,
) -> Vec<(EcoString, Value)> {
    use crate::entities::layout_types::{Align2D, HAlign};
    let align = raw
        .options
        .align
        .map(|h| Value::Align(Align2D { h: Some(h), v: None }))
        .or_else(|| styles.custom("raw.align").cloned())
        .unwrap_or(Value::Align(Align2D { h: Some(HAlign::Start), v: None }));
    let syntaxes = if let Some(sources) = raw.options.syntaxes.as_ref() {
        Value::Array(sources.iter().map(|source| source.source.clone()).collect())
    } else {
        styles
            .custom("raw.syntaxes")
            .cloned()
            .unwrap_or_else(|| Value::Array(Vec::new()))
    };
    let theme = if let Some(source) = raw.options.theme.as_ref() {
        source.source.clone()
    } else if let Some(none) = raw.options.theme_none {
        if none {
            Value::None
        } else {
            Value::Auto
        }
    } else {
        styles.custom("raw.theme").cloned().unwrap_or(Value::Auto)
    };
    let tab_size = raw.options.tab_size.map(|size| size as i64).unwrap_or(
        if let Some(Value::Int(size)) = styles.custom("raw.tab-size") {
            *size
        } else {
            2
        },
    );
    vec![
        ("text".into(), Value::Str(raw.text.clone())),
        ("block".into(), Value::Bool(raw.block)),
        (
            "lang".into(),
            raw.lang
                .clone()
                .map(Value::Str)
                .or_else(|| styles.custom("raw.lang").cloned())
                .unwrap_or(Value::None),
        ),
        ("align".into(), align),
        ("syntaxes".into(), syntaxes),
        ("theme".into(), theme),
        ("tab-size".into(), Value::Int(tab_size)),
        (
            "lines".into(),
            Value::Array(
                super::intercept::raw_lines(raw)
                    .into_iter()
                    .map(Value::Content)
                    .collect(),
            ),
        ),
    ]
}

fn realize_occurrence(
    node: &Content,
    rules: &[ShowRule],
    ctx: &mut EvalContext,
    engine: &mut Engine<'_>,
    root_only: bool,
) -> SourceResult<Option<Content>> {
    let label = ctx.occurrence_label.take();
    let node = crate::compiler::realize::locate(node.clone(), ctx);
    let Content::Located(located) = &node else { unreachable!() };
    let location = located.location;
    let preview = crate::compiler::realize::figure::preview(&node, engine.styles)?;
    let mut set_chain = StyleChain::empty();
    for rule in rules {
        if let Transformation::Style(styles) = &rule.transform {
            if selector_matching::selector_matches(&preview, &rule.selector)
                && !ctx.occurrence_show_results.contains_key(&(location, rule.id))
            {
                ctx.occurrence_show_results.insert((location, rule.id), None);
                set_chain = crate::entities::elements::table_cell::TableCellProperties::chain_styles(&set_chain, styles);
            }
        }
    }
    let effective_styles = if crate::compiler::realize::figure::is_figure(&node) {
        crate::entities::elements::table_cell::TableCellProperties::chain_styles(
            engine.styles,
            &Styles::from_delta(set_chain.collapse()),
        )
    } else {
        engine.styles.clone()
    };
    let previous_styles = std::mem::replace(engine.styles, effective_styles);
    let result = (|| {
        let node = crate::compiler::realize::figure::prepare(&node, ctx, engine)?;
        let argument = prepared_argument(
            &node,
            label.as_ref(),
            &crate::entities::elements::table_cell::TableCellProperties::chain_styles(
                engine.styles,
                &Styles::from_delta(set_chain.collapse()),
            ),
        );
        let mut work = node.clone();
        let mut applied = false;
        for rule in rules.iter().rev() {
            if matches!(rule.transform, Transformation::Style(_))
                || !selector_matching::selector_matches(&preview, &rule.selector)
            {
                continue;
            }
            let key = (location, rule.id);
            if let Some(cached) = ctx.occurrence_show_results.get(&key) {
                if let Some(product) = cached {
                    work = product.clone();
                    applied = true;
                    break;
                }
                continue;
            }
            if ctx.occurrence_show_depth
                >= crate::entities::world_types::Route::MAX_SHOW_RULE_DEPTH
            {
                let cycle = ctx.full_error
                    && ctx.occurrence_show_path.contains(&node.morph_canon());
                return Err(vec![
                    crate::compiler::eval::show_rule_termination::show_rule_depth_exceeded_error(
                        Span::detached(),
                        cycle,
                        ctx.full_error,
                    ),
                ]);
            }
            ctx.occurrence_show_results.insert(key, None);
            ctx.occurrence_show_depth += 1;
            if ctx.full_error {
                ctx.occurrence_show_path.push(node.morph_canon());
            }
            let result = (|| {
                let produced = match &rule.transform {
                    Transformation::Func(func) => {
                        let mut scopes = Scopes::new(None);
                        let previous_defer = ctx.defer_show_rules;
                        if root_only {
                            ctx.defer_show_rules = true;
                        }
                        let result = call_located_show_recipe(
                            func,
                            &argument,
                            (location, rule.id),
                            &mut scopes,
                            ctx,
                            engine,
                        );
                        ctx.defer_show_rules = previous_defer;
                        show_result(result?)
                    }
                    Transformation::Content(content) => content.clone(),
                    Transformation::Str(text) => Content::text(text.as_str()),
                    Transformation::Style(_) => unreachable!(),
                };
                if root_only {
                    Ok(produced)
                } else {
                    realize_occurrences(&produced, rules, ctx, engine)
                }
            })();
            ctx.occurrence_show_depth -= 1;
            if ctx.full_error {
                ctx.occurrence_show_path.pop();
            }
            match result {
                Ok(product) => {
                    ctx.occurrence_show_results.insert(key, Some(product.clone()));
                    work = product;
                    applied = true;
                }
                Err(errors) => {
                    ctx.occurrence_show_results.remove(&key);
                    return Err(errors);
                }
            }
            break;
        }
        let mut delta = set_chain.collapse();
        mark_heading_show_set(&mut delta, &node, &work);
        mark_bibliography_hanging(&mut delta, &node, &work);
        work = release_title_numbering(work, &delta);
        let raw_overrides = raw_show_set_overrides(&delta);
        let wrapped = !delta.is_empty();
        if wrapped {
            work = Content::styled(Box::new(work), Styles::from_delta(delta));
        }
        // Locatable elements parity (2026-12-04): a located raw keeps its
        // defaults beneath its show-set, as on the ordinary path.
        if applied || wrapped {
            if let Content::Raw(raw) = located.body.source_body() {
                work = with_raw_defaults(work, raw_overrides, raw.block);
            }
            work = with_equation_font_scope(work, &node);
        }
        if applied || wrapped {
            Ok(Some(Content::Realized(Arc::new(
                crate::entities::content::RealizedContent {
                    original: if crate::compiler::realize::figure::is_figure(&node)
                        && wrapped
                    {
                        let Content::Located(located) = &node else {
                            unreachable!("occurrence root is located")
                        };
                        Content::Located(Arc::new(
                            crate::entities::content::LocatedContent {
                                location: located.location,
                                body: Content::styled(
                                    located.body.clone(),
                                    Styles::from_delta(set_chain.collapse()),
                                ),
                            },
                        ))
                    } else {
                        node
                    },
                    visual: work,
                },
            ))))
        } else {
            // Even an unmatched fresh product must keep its newly allocated identity.
            Ok(Some(node))
        }
    })();
    *engine.styles = previous_styles;
    result
}

/// A completed visual already carries its recipe result. Visiting its aliases
/// again must not substitute that complete result into each emitted alias.
/// Collect only visual locations: consumed originals remain query provenance.
fn completed_visual_locations(
    content: &Content,
) -> std::collections::HashSet<crate::entities::location::Location> {
    let mut locations = std::collections::HashSet::new();
    let _ = content.map_content(&mut |node| {
        if let Content::Realized(realized) = node {
            let _ = realized.visual.map_content(&mut |visual| {
                if let Content::Located(located) = visual {
                    locations.insert(located.location);
                }
                Ok(None)
            });
        }
        Ok(None)
    });
    locations
}

/// Preserve the lexical rule snapshot at insertion of an alias into markup.
/// Text rules and paragraph preparation keep their separate coordinating path.
pub(crate) fn realize_inserted_occurrences(
    content: Content,
    ctx: &mut EvalContext,
    engine: &mut Engine<'_>,
) -> SourceResult<Content> {
    let rules: Vec<ShowRule> = engine
        .show_rules
        .iter()
        .filter(|rule| selector_matching::is_node_rule(&rule.selector))
        .cloned()
        .collect();
    if rules.is_empty() {
        Ok(content)
    } else {
        realize_occurrences(&content, &rules, ctx, engine)
    }
}

fn realize_occurrences(
    content: &Content,
    rules: &[ShowRule],
    ctx: &mut EvalContext,
    engine: &mut Engine<'_>,
) -> SourceResult<Content> {
    let content =
        crate::compiler::realize::realize_table_insertions(content.clone(), ctx, engine)?;
    let content = crate::compiler::realize::bare_math::prepare(&content, engine.styles)?;
    let completed_visuals = completed_visual_locations(&content);
    content.map_content(&mut |child| {
        if matches!(child, Content::Realized(_))
            || matches!(child, Content::Located(e) if completed_visuals.contains(&e.location))
        {
            return Ok(None);
        }
        if crate::compiler::introspect::extract_payload::extract_payload(child).is_some() {
            realize_occurrence(child, rules, ctx, engine, false)
        } else {
            Ok(None)
        }
    })
}

/// Call a show recipe with the realized styles of its element known.
pub(crate) fn call_show_recipe(
    func: &crate::entities::func::Func,
    args: Args,
    scopes: &mut Scopes<'_>,
    ctx: &mut EvalContext,
    engine: &mut Engine<'_>,
) -> SourceResult<Value> {
    let previous = std::mem::replace(&mut ctx.show_styles_known, true);
    let result = call_dispatch::apply_func(func.clone(), args, scopes, ctx, engine);
    ctx.show_styles_known = previous;
    result
}

fn call_located_show_recipe(
    func: &crate::entities::func::Func,
    argument: &Value,
    occurrence: (crate::entities::location::Location, crate::entities::show::RuleId),
    scopes: &mut Scopes<'_>,
    ctx: &mut EvalContext,
    engine: &mut Engine<'_>,
) -> SourceResult<Value> {
    let args = Args::positional(vec![argument.clone()]);
    if ctx.in_context {
        return call_show_recipe(func, args, scopes, ctx, engine);
    }
    let reads = std::mem::replace(
        &mut *ctx.context_reads.borrow_mut(),
        super::super::context_reads::ContextReads::new(),
    );
    let mut sink = crate::entities::sink::Sink::new();
    let result = {
        let mut tracked = crate::compiler::eval::Track::track_mut(&mut sink);
        let mut eager = Engine {
            world: engine.world,
            font_metrics: engine.font_metrics,
            route: engine.route,
            styles: &mut *engine.styles,
            show_rules: &mut *engine.show_rules,
            active_guards: &mut *engine.active_guards,
            current_file: engine.current_file,
            sink: &mut tracked,
        };
        call_show_recipe(func, args, scopes, ctx, &mut eager)
    };
    let observed = std::mem::replace(&mut *ctx.context_reads.borrow_mut(), reads);
    let demanded = !observed.reads.is_empty()
        || matches!(&result, Err(errors) if errors.iter().any(|error| {
            error.message.key == crate::entities::source_result::MessageKey::ContextRequired
        }));
    if !demanded {
        for warning in sink.into_diagnostics() {
            engine.sink.warn_diagnostic(warning);
        }
        return result;
    }
    let (location, rule) = occurrence;
    let closure = crate::entities::func::Func::native_with_engine(
        "show-rule-context",
        show_rule_context,
    )
    .with(Args::positional(vec![
        Value::Func(func.clone()),
        Value::Array(vec![argument.clone()]),
        Value::Location(location),
        Value::Int(rule as i64),
    ]));
    let id = ctx.next_context_id();
    Ok(Value::Content(crate::compiler::realize::capture_context_recipe(
        Content::ContextBlock(Arc::new(
            crate::entities::elements::context_block::ContextBlockElem { id, closure },
        )),
        ctx,
        engine,
    )))
}

fn show_rule_context(
    ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _file: crate::entities::file_id::FileId,
    scopes: &mut Scopes<'_>,
    engine: &mut Engine<'_>,
) -> SourceResult<Value> {
    let [Value::Func(func), Value::Array(argument), Value::Location(location), Value::Int(rule)] =
        args.items.as_slice()
    else {
        unreachable!("bound by call_located_show_recipe")
    };
    ctx.occurrence_show_results
        .entry((*location, *rule as u64))
        .or_insert(None);
    let previous = ctx.current_location.replace(*location);
    let result =
        call_show_recipe(func, Args::positional(argument.clone()), scopes, ctx, engine);
    ctx.current_location = previous;
    result.map(|value| Value::Content(show_result(value)))
}

#[cfg(test)]
mod string_transformation_tests {
    use crate::contracts::world::World;
    use crate::entities::file_id::FileId;
    use crate::entities::font_book::FontBook;
    use crate::entities::source::Source;
    use crate::entities::world_types::{
        Bytes, Datetime, FileError, FileResult, Font, Library,
    };

    struct TestWorld {
        library: Library,
        book: FontBook,
        source: Source,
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

    fn evaluate(text: &str) -> crate::entities::source_result::SourceResult<String> {
        let world = TestWorld {
            library: Library::new(),
            book: FontBook::new(),
            source: Source::new(
                FileId::from_raw(std::num::NonZeroU16::new(1).unwrap()),
                text.into(),
            )
            .expect("valid fixture"),
        };
        let (result, _) =
            super::super::super::tests::eval_for_test_keep_sink(&world, &world.source);
        result.map(|module| module.content().unwrap().plain_text().trim().to_string())
    }

    #[test]
    fn element_selector_accepts_a_string_transformation() {
        assert_eq!(
            evaluate("#show rect: \"world\"\nhello #rect()").unwrap(),
            "hello world"
        );
    }

    #[test]
    fn show_recipes_read_the_styles_of_their_element() {
        for source in [
            "#show emph: it => target()\n_x_",
            "#show emph: it => [#text.size]\n_x_",
            "#show \"q\": it => target()\nq",
            "#show regex(\"w+\"): it => target()\nwww",
            "#show <l>: it => target()\n#[z]<l>",
        ] {
            let text = evaluate(source).unwrap_or_else(|e| panic!("{source}: {e:?}"));
            assert!(text == "paged" || text == "11pt", "{source}: {text}");
        }
    }

    fn evaluate_content(
        text: &str,
    ) -> (
        crate::entities::source_result::SourceResult<crate::entities::content::Content>,
        Vec<crate::entities::source_result::SourceDiagnostic>,
    ) {
        let world = TestWorld {
            library: Library::new(),
            book: FontBook::new(),
            source: Source::new(
                FileId::from_raw(std::num::NonZeroU16::new(1).unwrap()),
                text.into(),
            )
            .expect("valid fixture"),
        };
        let (result, sink) =
            super::super::super::tests::eval_for_test_keep_sink(&world, &world.source);
        (result.map(|module| module.content().unwrap().clone()), sink.into_diagnostics())
    }

    #[test]
    fn a_matched_math_symbol_stays_a_symbol() {
        let shown = |source: &str| {
            format!("{:?}", evaluate_content(source).0.expect("valid source"))
        };
        let math = shown("#show \"x\": set text(red)\n$x$");
        assert!(math.contains("symbol(\"x\")"), "{math}");
        let markup = shown("#show \"x\": set text(red)\nx");
        assert!(markup.contains("text(\"x\")"), "{markup}");
    }

    #[test]
    fn a_size_style_written_around_an_equation_has_no_effect() {
        let shown = |source: &str| {
            format!("{:?}", evaluate_content(source).0.expect("valid source"))
        };
        for name in ["display", "inline", "script", "sscript"] {
            assert_eq!(shown(&format!("#math.{name}($x$)")), shown("#$x$"), "{name}");
        }
        let bold = shown("#math.bold($x$)");
        assert!(bold.contains("math.styled("), "{bold}");
        assert!(shown("#math.display($x$.body)").contains("math.styled("));
    }

    fn context_producers(content: &crate::entities::content::Content) -> usize {
        format!("{content:?}").matches("ContextBlockElem").count()
    }

    #[test]
    fn show_recipes_demanding_introspection_become_context_producers() {
        for source in [
            "#show heading: it => counter(heading).get()\n= A",
            "#show heading: it => [#it.body #counter(heading).display()]\n#set heading(numbering: \"1.\")\n= A\n= B",
            "#show heading: it => [#here() #it.body]\n= A",
            "#show heading: it => [#counter(heading).get() #str(it.label)]\n= A <x>",
            "#show heading: it => [#query(heading).len() #it.body]\n= A",
            "#show heading: it => { let _ = numbering(\"\u{5d0}\", 0); counter(heading).get() }\n= A",
        ] {
            let (content, warnings) = evaluate_content(source);
            let content = content.unwrap_or_else(|e| panic!("{source}: {e:?}"));
            assert!(context_producers(&content) > 0, "{source}");
            assert!(warnings.is_empty(), "{source}: {warnings:?}");
        }
    }

    #[test]
    fn show_recipes_without_introspection_stay_eager() {
        for source in [
            "#show heading: it => it.body\n= A",
            "#show heading: it => [#text.size #it.body]\n= A",
            "#show heading: it => context it.body\n= A",
        ] {
            let (content, _) = evaluate_content(source);
            let content = content.unwrap_or_else(|e| panic!("{source}: {e:?}"));
            let expected = usize::from(source.contains("context"));
            assert_eq!(context_producers(&content), expected, "{source}");
        }
        let (content, _) = evaluate_content("#show heading: it => it.body + [!]\n= A");
        assert_eq!(content.unwrap().plain_text().trim(), "A!");
        let (content, warnings) = evaluate_content(
            "#show heading: it => { let _ = numbering(\"\u{5d0}\", 0); it.body }\n= A",
        );
        assert!(content.is_ok());
        assert_eq!(warnings.len(), 1, "{warnings:?}");
    }

    #[test]
    fn show_recipe_errors_without_demand_keep_their_message() {
        let (content, _) = evaluate_content("#show heading: it => 1 + \"a\"\n= A");
        let errors = content.expect_err("eager error");
        assert!(errors[0].described().starts_with("CannotAdd"), "{errors:?}");
    }

    #[test]
    fn show_recipes_receive_prepared_located_elements() {
        for (source, expected) in [
            ("#set heading(numbering: \"(I)\")\n#show heading: it => it.numbering\n= H", "(I)"),
            ("#show heading: it => [#it.has(\"label\") #str(it.label) #(\"label\" in it.fields())]\n= A <x>", "true x true"),
            ("#show heading: it => [#it.has(\"label\")]\n= A", "false"),
            ("#show raw: it => [#it.lines.len() #it.lines.at(1).text #it.lines.at(1).count #it.tab-size]\n```\na\nb\n```", "2 b 2 2"),
            ("#set table(columns: (10pt, auto))\n#show table: it => repr(it.columns)\n#table[A][B]", "(0% + 10pt, auto)"),
            ("#show table: it => repr((it.rows, it.fill, it.align, it.inset))\n#table(columns: 2)[A][B]", "((), none, auto, 0% + 5pt)"),
            ("#show table: it => [#it.has(\"label\")]\n#table[A] <t>", "true"),
            ("#show heading: it => text(fill: red, it) + [!]\n= A", "A!"),
            ("#show heading: it => { [<]; it; [>] }\n= A", "<A>"),
        ] {
            let text = evaluate(source).unwrap_or_else(|e| panic!("{source}: {e:?}"));
            assert_eq!(text, expected, "{source}");
        }
    }

    #[test]
    fn show_recipes_receive_synthesized_figures() {
        for (source, expected) in [
            ("#show figure: it => repr(it.numbering)\n#figure([A], caption: [c])", "\"1\""),
            ("#show figure: it => repr(it.numbering)\n#figure([A], numbering: \"a\")", "\"a\""),
            ("#set figure(numbering: \"i\")\n#show figure: it => repr(it.numbering)\n#figure([A])", "\"i\""),
            ("#show figure: it => repr(it.counter)\n#figure([A], kind: \"x\", supplement: [X])", "counter(figure.where(kind: \"x\"))"),
            ("#show figure: it => repr((it.gap, it.outlined, it.supplement, it.kind))\n#figure(table[x])", "(0.65em, true, [Table], table)"),
            ("#show figure: it => [#it.caption.supplement #it.caption.numbering #it.caption.body]\n#figure([A], caption: [c], supplement: [S])", "S 1 c"),
            ("#show figure: it => it.caption\n#show figure.caption: it => [#it.supplement #it.body]\n#figure([A], caption: [c], supplement: [S])", "S c"),
            ("#show figure: it => [#str(it.label) #it.has(\"counter\")]\n#figure([A]) <f>", "f true"),
        ] {
            let text = evaluate(source).unwrap_or_else(|e| panic!("{source}: {e:?}"));
            assert_eq!(text, expected, "{source}");
        }
    }

    #[test]
    fn unprepared_elements_keep_unknown_fields() {
        for source in ["#table[A].columns", "#heading[A].numbering"] {
            let errors = evaluate(source).expect_err(source);
            assert!(
                errors[0].described().starts_with("FieldNotKnownYet")
                    || errors[0].described().starts_with("ElementNoField"),
                "{source}: {errors:?}"
            );
        }
    }

    #[test]
    fn show_recipes_display_any_returned_value() {
        assert_eq!(evaluate("#show emph: it => (1, 2)\n_x_").unwrap(), "(1, 2)");
        assert_eq!(evaluate("#show emph: it => 3pt\n_x_").unwrap(), "3pt");
        assert_eq!(evaluate("#show \"q\": it => 7\nq").unwrap(), "7");
    }
}

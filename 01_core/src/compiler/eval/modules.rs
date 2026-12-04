//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/eval/modules.md
//! @prompt-hash 7ba88a91
//! @layer L1
//! @updated 2026-11-06
//!
//! Armos `ModuleImport` e `ModuleInclude` do eval — detecção de ciclos e
//! recursão em Route. Extraído do dispatcher no Passo 96.2 conforme
//! ADR-0037 Regra 4. Assinaturas simplificadas no Passo 109 (ADR-0044)
//! via `Engine<'_>`.

use std::str::FromStr;
use std::sync::Arc;

use comemo::TrackedMut;

use crate::compiler::scopes::Scopes;
use crate::compiler::stdlib::{found_diags, key_diag, key_diags, message_diags};
use crate::entities::ast::code::{BareImportError, Imports, ModuleImport, ModuleInclude};
use crate::entities::ast::expr::Expr;
use crate::entities::ast::AstNode;
use crate::entities::engine::Engine;
use crate::entities::module::Module;
use crate::entities::package_spec::PackageSpec;
use crate::entities::show::{RuleId, ShowRule};
use crate::entities::source::Source;
use crate::entities::source_result::{
    Message, MessageArg, MessageKey, SourceDiagnostic, SourceResult, Tracepoint,
};
use crate::entities::span::{Span, Spanned};
use crate::entities::style_chain::StyleChain;
use crate::entities::value::Value;
use crate::entities::world_types::{Library, Route};

use super::{eval_expr, eval_markup, EvalContext};

/// Avalia um ficheiro sintaticamente validado num módulo isolado.
///
/// O ficheiro é avaliado com scope base próprio (stdlib + cores predefinidas +
/// `text`) e um `Engine`/`EvalContext` locais, de modo que `#set`/`#show` e o
/// conteúdo de markup do ficheiro importado não vazam para o importador — só os
/// bindings (`#let`/`#fn`) são expostos via `Module::scope()`. Espelha o
/// `run_pass` do eval principal (Passo 109, ADR-0044), mas numa única passagem
/// (o conteúdo é descartado). Ver `00_nucleo/prompts/core/compiler/eval/mod.md` §P679.
fn eval_imported_file(
    source: &Source,
    name: &str,
    ctx: &EvalContext,
    engine: &mut Engine<'_>,
) -> SourceResult<Module> {
    let src_id = source.id();

    // Query current inputs even when the caller has a reusable builtin graph.
    let inputs = engine.world.inputs();
    let (_, stdlib_snapshot) =
        super::stdlib_snapshot::resolve(&ctx.stdlib_snapshot, &inputs, ctx.features);
    let library = Library::with_global(
        stdlib_snapshot.as_ref().expect("resolved builtin graph").global(),
    );
    let mut module_scopes = Scopes::new(Some(&library));

    // Frame filho: segmento de rota com o `id` do ficheiro importado.
    let local_route = Route::extend(engine.route).with_id(src_id);

    // Engine local isolado: estilos/show-rules/guards próprios (não partilhados
    // com o importador). O `sink` é reborrowed para que warnings do ficheiro
    // importado cheguem ao caller. Quando a chamada retorna, o Engine do
    // chamador permanece intacto.
    let mut styles = StyleChain::default_chain();
    let mut show_rules: Arc<[ShowRule]> = Arc::from([]);
    let mut active_guards: Vec<RuleId> = Vec::new();
    let mut local_sink = TrackedMut::reborrow_mut(&mut *engine.sink);
    let mut local_engine = Engine {
        world: engine.world,
        font_metrics: engine.font_metrics,
        route: local_route.track(),
        styles: &mut styles,
        show_rules: &mut show_rules,
        active_guards: &mut active_guards,
        current_file: src_id,
        sink: &mut local_sink,
    };

    // Contexto local: herda `full_error`, features e target, mas corre sem
    // aplicar show-rules: o conteúdo é descartado e só os bindings interessam.
    let mut local_ctx = EvalContext::new();
    local_ctx.stdlib_snapshot = std::cell::RefCell::new(stdlib_snapshot);
    local_ctx.full_error = ctx.full_error;
    local_ctx.features = ctx.features;
    local_ctx.target = ctx.target;
    local_ctx.apply_show_rules = false;

    eval_markup(source.root(), &mut module_scopes, &mut local_ctx, &mut local_engine)?;
    if let Some(flow) = local_ctx.flow {
        return Err(vec![flow.forbidden()]);
    }

    let module_scope = module_scopes.exit();
    Ok(Module::new(name.to_string(), module_scope))
}

fn trace_source_errors(
    mut errors: Vec<SourceDiagnostic>,
    point: Tracepoint,
    span: Span,
) -> Vec<SourceDiagnostic> {
    for error in &mut errors {
        error.trace.push(Spanned::new(point.clone(), span));
    }
    errors
}

/// Carrega e avalia o ficheiro ou pacote `path` como módulo isolado.
///
/// Pacotes (`@preview/...`) são resolvidos por `world.resolve_package` (P681;
/// I/O em L3) e ficheiros locais por `world.include_source` (P679). O módulo
/// leva o nome do pacote ou o stem do caminho.
fn import_str(
    path: &str,
    source_span: Span,
    import_span: Span,
    ctx: &EvalContext,
    engine: &mut Engine<'_>,
) -> SourceResult<Module> {
    let (source, name) = if path.starts_with('@') {
        let spec =
            PackageSpec::from_str(path).map_err(|e| message_diags(source_span, e.0))?;
        let source = engine
            .world
            .resolve_package(&spec)
            .map_err(|msg| message_diags(source_span, msg))?;
        (source, spec.name.to_string())
    } else {
        let source = engine
            .world
            .include_source(engine.current_file, path)
            .map_err(|msg| message_diags(source_span, msg))?;
        (source, path_stem(path))
    };
    import_loaded(&source, &name, path.to_string(), source_span, import_span, ctx, engine)
}

/// Carrega e avalia o ficheiro de um valor `path` como módulo isolado.
fn import_path(
    path: &crate::entities::path::RootedPath,
    source_span: Span,
    import_span: Span,
    ctx: &EvalContext,
    engine: &mut Engine<'_>,
) -> SourceResult<Module> {
    let source = engine
        .world
        .include_path(path)
        .map_err(|msg| message_diags(source_span, msg))?;
    let trace = path.vpath().get_with_slash().to_string();
    let name = path_stem(&trace);
    import_loaded(&source, &name, trace, source_span, import_span, ctx, engine)
}

fn path_stem(path: &str) -> String {
    std::path::Path::new(path)
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or_default()
        .to_string()
}

/// Ciclo, validação sintática e avaliação isolada de um ficheiro carregado,
/// com o traço de import nos erros.
fn import_loaded(
    source: &Source,
    name: &str,
    trace: String,
    source_span: Span,
    import_span: Span,
    ctx: &EvalContext,
    engine: &mut Engine<'_>,
) -> SourceResult<Module> {
    // Detecção de ciclo via `Route::contains` (ADR-0033, ADR-0036).
    if engine.route.contains(source.id()) {
        return Err(key_diags(source_span, MessageKey::CyclicImport, vec![]));
    }
    super::syntax_diagnostics::validate_syntax(source.root(), |diagnostic| {
        engine.sink.warn_diagnostic(diagnostic);
    })
    .map_err(|errors| {
        trace_source_errors(errors, Tracepoint::Import(trace.clone()), import_span)
    })?;
    eval_imported_file(source, name, ctx, engine).map_err(|errors| {
        trace_source_errors(errors, Tracepoint::Import(trace), import_span)
    })
}

pub(super) fn eval_module_import(
    import: ModuleImport<'_>,
    scopes: &mut Scopes<'_>,
    ctx: &mut EvalContext,
    engine: &mut Engine<'_>,
) -> SourceResult<Value> {
    use super::bindings::{module_field_gate, value_scope, NoScope};
    use crate::entities::ast::code::ImportItem;

    // A fonte é avaliada como expressão e decidida pelo valor
    // (`typst-eval/src/import.rs:23-59`): `str` e `path` carregam ficheiro ou
    // pacote; módulo, função nativa e tipo são usados diretamente.
    let source_expr = import.source();
    let source_span = source_expr.span();
    let value = match source_expr {
        Expr::Str(s) => Value::Str(s.get()?.into()),
        _ => eval_expr(source_expr, scopes, ctx, engine)?,
    };
    let (source, loaded) = match value {
        Value::Str(path) => (
            Value::Module(import_str(&path, source_span, import.span(), ctx, engine)?),
            true,
        ),
        Value::Path(path) => (
            Value::Module(import_path(&path, source_span, import.span(), ctx, engine)?),
            true,
        ),
        other => {
            match value_scope(&other) {
                Ok(_) => {}
                Err(NoScope::UserFunction) => {
                    return Err(key_diags(
                        source_span,
                        MessageKey::CannotImportFromUserFunctions,
                        vec![],
                    ))
                }
                Err(NoScope::NotScoped) => {
                    return Err(found_diags(
                        source_span,
                        &["path", "module", "function", "type"],
                        &other,
                    ))
                }
            }
            (other, false)
        }
    };

    // Com `as`, a própria fonte é ligada sob o novo nome, antes dos itens.
    let new_name = import.new_name();
    if let Some(new_name) = new_name {
        if matches!(source_expr, Expr::Ident(ident) if ident.get() == new_name.get()) {
            engine.sink.warn_diagnostic(SourceDiagnostic::warning(
                new_name.span(),
                Message::new(MessageKey::UnnecessaryImportRename, vec![]),
            ));
        }
        scopes.define(new_name.get(), source.clone());
    }

    let Ok(scope) = value_scope(&source) else {
        unreachable!("import sources are scoped values");
    };
    match import.imports() {
        None if new_name.is_none() => {
            let dynamic = loaded && !matches!(source_expr, Expr::Str(_));
            match import.bare_name() {
                Ok(name) if !dynamic => {
                    if matches!(source_expr, Expr::Ident(_)) {
                        engine.sink.warn_diagnostic(SourceDiagnostic::warning(
                            source_span,
                            Message::new(MessageKey::ImportHasNoEffect, vec![]),
                        ));
                    }
                    scopes.define(&name, source.clone());
                }
                Ok(_) | Err(BareImportError::Dynamic) => {
                    return Err(vec![key_diag(
                        source_span,
                        MessageKey::DynamicImportNeedsName,
                        vec![],
                    )
                    .with_hint(Message::new(MessageKey::TryNameImportAs, vec![]))]);
                }
                Err(BareImportError::PathInvalid | BareImportError::PackageInvalid) => {
                    return Err(vec![key_diag(
                        source_span,
                        MessageKey::InvalidModuleName,
                        vec![],
                    )
                    .with_hint(Message::new(MessageKey::TryRenameImportAs, vec![]))]);
                }
            }
        }
        None => {}
        Some(Imports::Wildcard) => {
            for (name, value) in scope.members() {
                scopes.define(&name, value);
            }
        }
        Some(Imports::Items(items)) => {
            // Cada item percorre o seu caminho componente a componente
            // (`typst-eval/src/import.rs:113-168`); os erros são devolvidos
            // juntos depois de ligar os itens válidos.
            let mut errors = Vec::new();
            for item in items.iter() {
                let mut path = item.path().iter().peekable();
                let mut owner = source.clone();
                while let Some(component) = path.next() {
                    let field = component.get();
                    let Ok(current) = value_scope(&owner) else {
                        unreachable!("item paths only descend into scoped values");
                    };
                    if let Some(feature) = module_field_gate(&owner, field, ctx.features)
                    {
                        errors.push(
                            key_diag(
                                component.span(),
                                MessageKey::ImportFeatureNotEnabled,
                                vec![
                                    MessageArg::Name(field.to_string()),
                                    MessageArg::Name(feature.to_string()),
                                ],
                            )
                            .with_hint(Message::new(
                                MessageKey::TryEnablingFeature,
                                vec![MessageArg::Name(feature.to_string())],
                            ))
                            .with_hint(Message::new(
                                MessageKey::SeeCompilerFeatures,
                                vec![],
                            )),
                        );
                        break;
                    }
                    let Some(value) = current.get(field) else {
                        errors.push(key_diag(
                            component.span(),
                            MessageKey::UnresolvedImport,
                            vec![],
                        ));
                        break;
                    };
                    if path.peek().is_some() {
                        match value_scope(&value) {
                            Ok(_) => owner = value,
                            Err(NoScope::UserFunction) => {
                                errors.push(key_diag(
                                    component.span(),
                                    MessageKey::CannotImportFromUserFunctions,
                                    vec![],
                                ));
                                break;
                            }
                            Err(NoScope::NotScoped) => {
                                errors.extend(found_diags(
                                    component.span(),
                                    &["module", "function", "type"],
                                    &value,
                                ));
                                break;
                            }
                        }
                    } else {
                        if let ImportItem::Renamed(renamed) = item {
                            if renamed.original_name().get() == renamed.new_name().get() {
                                engine.sink.warn_diagnostic(SourceDiagnostic::warning(
                                    renamed.new_name().span(),
                                    Message::new(
                                        MessageKey::UnnecessaryImportRename,
                                        vec![],
                                    ),
                                ));
                            }
                        }
                        scopes.define(item.bound_name().get(), value);
                    }
                }
            }
            if !errors.is_empty() {
                return Err(errors);
            }
        }
    }

    Ok(Value::None)
}

pub(super) fn eval_module_include(
    include: ModuleInclude<'_>,
    scopes: &mut Scopes<'_>,
    ctx: &mut EvalContext,
    engine: &mut Engine<'_>,
) -> SourceResult<Value> {
    // Avaliar a expressão do caminho (normalmente uma string literal).
    let path_source = include.source();
    let path_span = path_source.span();
    let path_val = eval_expr(path_source, scopes, ctx, engine)?;
    let trace_path = match &path_val {
        Value::Str(path) => path.clone(),
        Value::Path(path) => path.vpath().get_with_slash().into(),
        Value::None
        | Value::Bool(..)
        | Value::Int(..)
        | Value::Float(..)
        | Value::Array(..)
        | Value::Dict(..)
        | Value::Module(..)
        | Value::Datetime(..)
        | Value::Func(..)
        | Value::Content(..)
        | Value::LocatedContent(..)
        | Value::Auto
        | Value::Length(..)
        | Value::Relative(..)
        | Value::Ratio(..)
        | Value::Angle(..)
        | Value::Color(..)
        | Value::Stroke(..)
        | Value::Fraction(..)
        | Value::Align(..)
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
        | Value::Type(..)
        | Value::SpotColorant(..) => "<invalid path>".into(),
    };
    let source = match path_val {
        Value::Str(s) => engine
            .world
            .include_source(engine.current_file, &s)
            .map_err(|msg| message_diags(path_span, msg))?,
        Value::Path(path) => engine
            .world
            .include_path(&path)
            .map_err(|msg| message_diags(path_span, msg))?,
        // Módulos importados não guardam o seu conteúdo (são avaliados sem
        // show rules e o conteúdo é descartado), então incluir um módulo
        // diferiria de incluir o seu ficheiro.
        Value::Module(_) => {
            return Err(vec![key_diag(
                path_span,
                MessageKey::CannotIncludeModule,
                vec![],
            )
            .with_hint(Message::new(MessageKey::TryIncludeModuleFile, vec![]))]);
        }
        other => {
            return Err(found_diags(path_span, &["path", "module"], &other));
        }
    };

    let src_id = source.id();
    // Detecção de ciclo via `Route::contains` real (ADR-0033, ADR-0036).
    if engine.route.contains(src_id) {
        return Err(key_diags(path_span, MessageKey::CyclicImport, vec![]));
    }

    super::syntax_diagnostics::validate_syntax(source.root(), |diagnostic| {
        engine.sink.warn_diagnostic(diagnostic);
    })
    .map_err(|errors| {
        trace_source_errors(
            errors,
            Tracepoint::Include(trace_path.to_string()),
            include.span(),
        )
    })?;

    // Frame filho: segmento de rota com `id` do módulo incluído.
    let child_route = Route::extend(engine.route).with_id(src_id);

    // Engine local com `route` e `current_file` novos (Passo 109, ADR-0044).
    // Quando a chamada retorna (sucesso ou erro via `?`), o Engine do
    // chamador permanece intacto.
    let mut local_sink = TrackedMut::reborrow_mut(&mut *engine.sink);
    let mut local_engine = Engine {
        world: engine.world,
        font_metrics: engine.font_metrics,
        route: child_route.track(),
        styles: &mut *engine.styles,
        show_rules: &mut *engine.show_rules,
        active_guards: &mut *engine.active_guards,
        current_file: src_id,
        sink: &mut local_sink,
    };
    eval_markup(source.root(), scopes, ctx, &mut local_engine).map_err(|errors| {
        trace_source_errors(
            errors,
            Tracepoint::Include(trace_path.to_string()),
            include.span(),
        )
    })
}

#[cfg(test)]
mod import_syntax_tests {
    use super::*;
    use crate::compiler::eval::{eval_with_full_error_target_and_features, EvalTarget};
    use crate::contracts::world::World;
    use crate::entities::compiler_features::{Feature, Features};
    use crate::entities::element_registry::ElementRegistry;
    use crate::entities::file_id::FileId;
    use crate::entities::font_book::FontBook;
    use crate::entities::sink::Sink;
    use crate::entities::source_result::Severity;
    use crate::entities::syntax_node::SyntaxErrorKind;
    use crate::entities::world_types::{
        Bytes, Datetime, FileError, FileResult, Font, Routines, Traced,
    };
    use comemo::Track;
    use std::num::NonZeroU16;
    struct ImportMockWorld {
        library: Library,
        book: FontBook,
        main: Source,
        files: std::collections::HashMap<String, Source>,
    }

    impl ImportMockWorld {
        fn new(main_text: &str, files: &[(&str, &str)]) -> Self {
            let main_id = FileId::from_raw(NonZeroU16::new(1).unwrap());
            let mut map = std::collections::HashMap::new();
            let mut next = 2u16;
            for (path, text) in files {
                let id = FileId::from_raw(NonZeroU16::new(next).unwrap());
                next += 1;
                map.insert(
                    path.to_string(),
                    Source::new(id, text.to_string()).expect("valid Source test fixture"),
                );
            }
            Self {
                library: Library::new(),
                book: FontBook::new(),
                main: Source::new(main_id, main_text.to_string())
                    .expect("valid Source test fixture"),
                files: map,
            }
        }
    }

    impl World for ImportMockWorld {
        fn library(&self) -> &Library {
            &self.library
        }
        fn book(&self) -> &FontBook {
            &self.book
        }
        fn main(&self) -> FileId {
            self.main.id()
        }
        fn source(&self, id: FileId) -> FileResult<Source> {
            if id == self.main.id() {
                Ok(self.main.clone())
            } else {
                self.files
                    .values()
                    .find(|s| s.id() == id)
                    .cloned()
                    .ok_or(FileError::NotFound(Default::default()))
            }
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
        fn include_source(
            &self,
            _current_file: FileId,
            path: &str,
        ) -> Result<Source, crate::entities::source_result::Message> {
            self.files.get(path).cloned().ok_or_else(|| {
                crate::entities::source_result::Message::external(format!(
                    "ficheiro não encontrado: {}",
                    path
                ))
            })
        }

        fn resolve_path(
            &self,
            _: FileId,
            path: &str,
        ) -> Result<
            crate::entities::path::RootedPath,
            crate::entities::source_result::Message,
        > {
            Ok(crate::entities::path::RootedPath::new(
                crate::entities::path::VirtualRoot::Project,
                crate::entities::path::VirtualPath::new(path).map_err(|e| {
                    crate::entities::source_result::Message::external(format!("{e:?}"))
                })?,
            ))
        }
        fn include_path(
            &self,
            path: &crate::entities::path::RootedPath,
        ) -> Result<Source, crate::entities::source_result::Message> {
            self.include_source(
                self.main(),
                path.vpath().get_with_slash().trim_start_matches('/'),
            )
        }
        fn resolve_package(
            &self,
            _: &crate::entities::package_spec::PackageSpec,
        ) -> Result<Source, crate::entities::source_result::Message> {
            self.include_source(self.main(), "bad.typ")
        }
    }

    fn run(
        world: &ImportMockWorld,
        features: Features,
        target: EvalTarget,
    ) -> (SourceResult<Module>, Vec<SourceDiagnostic>) {
        let mut sink = Sink::new();
        let result = eval_with_full_error_target_and_features(
            &Routines::new(),
            world,
            Traced::default().track(),
            sink.track_mut(),
            Route::root().track(),
            &world.main,
            &ElementRegistry::new(),
            false,
            target,
            features,
        );
        (result, sink.into_diagnostics())
    }
    fn features(mask: u8) -> Features {
        let mut features = Features::empty();
        for (bit, flag) in
            [(1, Feature::Html), (2, Feature::A11yExtras), (4, Feature::Bundle)]
        {
            if mask & bit != 0 {
                features.enable(flag);
            }
        }
        features
    }
    fn hard_errors(world: &ImportMockWorld) -> Vec<SourceDiagnostic> {
        world.files["bad.typ"]
            .root()
            .errors()
            .into_iter()
            .filter(|error| {
                !matches!(
                    error.kind,
                    SyntaxErrorKind::NoTextWithinStars
                        | SyntaxErrorKind::NoTextWithinUnderscores
                )
            })
            .map(|error| {
                let mut d = SourceDiagnostic::error(error.span, error.message.clone());
                d.hints = error.hints.clone();
                d
            })
            .collect()
    }
    fn check_invalid(text: &str, bad: &str, trace: &[&str]) {
        let world = ImportMockWorld::new(
            text,
            &[("bad.typ", bad), ("nested.typ", "#import \"bad.typ\" as child")],
        );
        let expected = hard_errors(&world);
        assert!(!expected.is_empty());
        let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            run(&world, Features::empty(), EvalTarget::Paged)
        }));
        let (result, _) =
            outcome.unwrap_or_else(|_| panic!("invalid source panicked: {text}/{bad}"));
        let errors = result.unwrap_err();
        assert_eq!(errors.len(), expected.len(), "{text}/{bad}: {errors:?}");
        for (actual, expected) in errors.iter().zip(expected) {
            assert_eq!(actual.severity, Severity::Error);
            assert_eq!(actual.described(), expected.message.to_string());
            assert_eq!(actual.span, expected.span);
            assert_eq!(
                actual.described_hints(),
                expected.hints.iter().map(|hint| hint.to_string()).collect::<Vec<_>>()
            );
            assert!(world.files["bad.typ"].span_byte_range(actual.span).is_some());
            assert_eq!(actual.trace.len(), trace.len(), "{text}: {:?}", actual.trace);
            for (point, name) in actual.trace.iter().zip(trace) {
                match &point.v {
                    Tracepoint::Import(path) | Tracepoint::Include(path) => {
                        assert_eq!(path, name)
                    }
                    other => panic!("unexpected trace {other:?}"),
                }
                assert!(!point.span.is_detached());
            }
        }
    }

    #[test]
    fn import_syntax_rejects_malformed_alias_items_and_wildcards_without_panic() {
        for bad in [
            "#let or(x)=x",
            "#let x = \"unterminated",
            "#let x =",
            "#let a = 0xzz\n#let b = \"\\u{110000}\"",
        ] {
            for text in [
                "#import \"bad.typ\" as sample",
                "#import \"bad.typ\": x",
                "#import \"bad.typ\": *",
            ] {
                check_invalid(text, bad, &["bad.typ"]);
            }
        }
    }
    #[test]
    fn import_syntax_include_string_path_and_nested_preserve_error_origin() {
        for text in ["#include \"bad.typ\"", "#include path(\"bad.typ\")"] {
            check_invalid(
                text,
                "#let x = \"unterminated",
                &[if text.contains("path(") { "/bad.typ" } else { "bad.typ" }],
            );
        }
        check_invalid(
            "#import \"nested.typ\" as outer",
            "#let or(x)=x",
            &["bad.typ", "nested.typ"],
        );
        check_invalid(
            "#include \"nested.typ\"",
            "#let or(x)=x",
            &["bad.typ", "nested.typ"],
        );
    }
    #[test]
    fn import_syntax_package_source_is_validated_with_package_trace() {
        check_invalid(
            "#import \"@preview/test:0.1.0\" as sample",
            "#let or(x)=x",
            &["@preview/test:0.1.0"],
        );
    }
    #[test]
    fn import_syntax_parse_error_precedes_prefix_effect_and_preserves_warnings() {
        check_invalid(
            "#import \"bad.typ\" as sample",
            "#panic(\"prefix executed\")\n#let or(x)=x",
            &["bad.typ"],
        );
        let world = ImportMockWorld::new(
            "#import \"bad.typ\" as sample",
            &[("bad.typ", "**\n#let or(x)=x")],
        );
        let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            run(&world, Features::empty(), EvalTarget::Paged)
        }));
        let (result, warnings) = outcome.expect("parser diagnostics must not panic");
        assert!(result.is_err());
        assert_eq!(warnings.len(), 1);
        assert_eq!(warnings[0].severity, Severity::Warning);
        assert_eq!(world.files["bad.typ"].span_byte_range(warnings[0].span), Some(0..2));
        assert!(!warnings[0].described_hints().is_empty());
    }
    #[test]
    fn import_syntax_empty_markup_warnings_are_nonfatal_and_deduplicated() {
        for text in [
            "#import \"bad.typ\" as a\n#import \"bad.typ\" as b",
            "#include \"bad.typ\"\n#include \"bad.typ\"",
        ] {
            let world = ImportMockWorld::new(text, &[("bad.typ", "** __\n#let x=42")]);
            let (result, warnings) = run(&world, Features::empty(), EvalTarget::Paged);
            result.unwrap();
            assert_eq!(warnings.len(), 2, "{warnings:?}");
            for (warning, range) in warnings.iter().zip([0..2, 3..5]) {
                assert_eq!(warning.severity, Severity::Warning);
                assert_eq!(
                    world.files["bad.typ"].span_byte_range(warning.span),
                    Some(range)
                );
                assert!(!warning.described_hints().is_empty());
                assert!(warning.trace.is_empty());
            }
        }
    }
    #[test]
    fn import_syntax_features_are_inherited_in_all_eight_profiles() {
        for mask in 0..8 {
            for (expr, bit, field, feature) in [
                ("std.html", 1, "html", "html"),
                ("std.pdf.header-cell", 2, "header-cell", "a11y-extras"),
                ("std.asset", 4, "asset", "bundle"),
            ] {
                let text = format!("#let value={expr}");
                let world = ImportMockWorld::new(
                    "#import \"bad.typ\" as sample",
                    &[("bad.typ", &text)],
                );
                let (result, warnings) = run(&world, features(mask), EvalTarget::Paged);
                assert!(warnings.is_empty());
                if mask & bit != 0 {
                    let module = result.unwrap();
                    assert!(matches!(
                        module.scope().get("sample"),
                        Some(Value::Module(_))
                    ));
                } else {
                    assert_eq!(
                        crate::entities::source_result::described(
                            &result.unwrap_err()[0]
                        ),
                        format!("FieldFeatureNotEnabled({field}, {feature})")
                    );
                }
            }
        }
    }
    #[test]
    fn import_syntax_bundle_target_is_inherited_without_enabling_other_targets() {
        for target in [EvalTarget::Paged, EvalTarget::Html, EvalTarget::Bundle] {
            let world = ImportMockWorld::new(
                "#import \"bad.typ\" as sample",
                &[("bad.typ", "#let child=document(\"child.html\")[hello]")],
            );
            let (result, _) = run(&world, features(5), target);
            if target == EvalTarget::Bundle {
                let module = result.unwrap();
                let Some(Value::Module(sample)) = module.scope().get("sample") else {
                    panic!("module binding")
                };
                assert!(matches!(sample.scope().get("child"), Some(Value::Content(_))));
            } else {
                assert_eq!(
                    crate::entities::source_result::described(&result.unwrap_err()[0]),
                    "DocumentBundleOnly"
                );
            }
        }
    }
    #[test]
    fn import_syntax_runtime_errors_keep_import_trace_and_valid_exports() {
        let world = ImportMockWorld::new(
            "#import \"bad.typ\" as sample",
            &[("bad.typ", "#panic(\"runtime executed\")")],
        );
        let (result, _) = run(&world, Features::empty(), EvalTarget::Paged);
        let errors = result.unwrap_err();
        assert_eq!(
            crate::entities::source_result::described(&errors[0]),
            "PanickedWith(runtime executed)"
        );
        assert!(
            matches!(errors[0].trace.last().map(|t|&t.v),Some(Tracepoint::Import(path)) if path=="bad.typ")
        );
        let world = ImportMockWorld::new(
            "#import \"bad.typ\": x\n#let result=x+1",
            &[("bad.typ", "#let x=42")],
        );
        let (result, warnings) = run(&world, Features::empty(), EvalTarget::Paged);
        assert!(warnings.is_empty());
        assert_eq!(result.unwrap().scope().get("result"), Some(&Value::Int(43)));
    }

    // Import sources package (2026-11-30): sources decided by value, item
    // paths, `as` with items and the language's diagnostics.
    const FILES: &[(&str, &str)] = &[
        ("m.typ", "#import \"n.typ\"\n#let v = 1"),
        ("n.typ", "#let w = 2"),
        ("1.typ", "#let v = 3"),
        ("c.typ", "#import \"c.typ\""),
        ("i.typ", "#include \"i.typ\""),
    ];

    fn eval_ok(text: &str, features: Features) -> (Module, Vec<SourceDiagnostic>) {
        let world = ImportMockWorld::new(text, FILES);
        let (result, warnings) = run(&world, features, EvalTarget::Paged);
        match result {
            Ok(module) => (module, warnings),
            Err(errors) => panic!("{text}: {errors:?}"),
        }
    }

    fn result_of(text: &str) -> Value {
        let (module, _) = eval_ok(text, Features::empty());
        module
            .scope()
            .get("r")
            .cloned()
            .unwrap_or_else(|| panic!("{text}: no `r`"))
    }

    fn errors_of(text: &str, features: Features) -> (Source, Vec<SourceDiagnostic>) {
        let world = ImportMockWorld::new(text, FILES);
        let (result, _) = run(&world, features, EvalTarget::Paged);
        (world.main.clone(), result.expect_err(text))
    }

    fn first_error(text: &str) -> (String, String) {
        let (main, errors) = errors_of(text, Features::empty());
        let range = main.span_byte_range(errors[0].span).expect("error span in main");
        (
            crate::entities::source_result::described(&errors[0]).to_string(),
            text[range].to_string(),
        )
    }

    #[test]
    fn import_sources_strings_and_paths_load_files_dynamically() {
        assert_eq!(
            result_of("#let p = \"m.typ\"\n#import p as q\n#let r = q.v"),
            Value::Int(1)
        );
        assert_eq!(
            result_of("#import \"m\" + \".typ\" as q: v\n#let r = v"),
            Value::Int(1)
        );
        assert_eq!(result_of("#import path(\"m.typ\"): v\n#let r = v"), Value::Int(1));
        assert_eq!(result_of("#import \"1.typ\" as one\n#let r = one.v"), Value::Int(3));
        assert_eq!(
            first_error("#let p = \"m.typ\"\n#import p"),
            ("DynamicImportNeedsName".into(), "p".into())
        );
        assert_eq!(
            first_error("#import path(\"m.typ\")"),
            ("DynamicImportNeedsName".into(), "path(\"m.typ\")".into())
        );
    }

    #[test]
    fn import_sources_functions_and_types_expose_their_scopes() {
        assert_eq!(
            result_of("#import enum: item\n#let r = item == enum.item"),
            Value::Bool(true)
        );
        assert_eq!(
            result_of("#import enum: *\n#let r = item == enum.item"),
            Value::Bool(true)
        );
        assert_eq!(
            result_of("#import table.cell as c\n#let r = c == table.cell"),
            Value::Bool(true)
        );
        assert_eq!(
            result_of(
                "#import array: zip\n#let r = zip((1, 2), (3, 4)) == ((1, 3), (2, 4))"
            ),
            Value::Bool(true)
        );
        assert_eq!(
            result_of(
                "#import array: *\n#let r = zip((1, 2), (3, 4)) == ((1, 3), (2, 4))"
            ),
            Value::Bool(true)
        );
        assert_eq!(
            result_of("#import str: from-unicode\n#let r = from-unicode(97)"),
            Value::Str("a".into())
        );
        assert_eq!(
            result_of("#import int: max\n#let r = max == int.max"),
            Value::Bool(true)
        );
        assert_eq!(
            result_of(
                "#let d = (e: enum)\n#import d.e: item\n#let r = item == enum.item"
            ),
            Value::Bool(true)
        );
    }

    #[test]
    fn import_sources_reject_closures_and_other_values() {
        let closure = ("CannotImportFromUserFunctions".to_string(), "f".to_string());
        assert_eq!(first_error("#let f(x) = x\n#import f: *"), closure);
        assert_eq!(first_error("#let f(x) = x\n#import f as g"), closure);
        assert_eq!(
            first_error("#let f(x) = x\n#import f.with(1): *"),
            ("CannotImportFromUserFunctions".into(), "f.with(1)".into())
        );
        assert_eq!(
            first_error("#import 1: a"),
            ("ExpectedFound(path|module|function|type, integer)".into(), "1".into())
        );
        assert_eq!(
            first_error("#let s = 1.5\n#import s as t"),
            ("ExpectedFound(path|module|function|type, float)".into(), "s".into())
        );
    }

    #[test]
    fn import_sources_items_walk_nested_paths() {
        assert_eq!(result_of("#import std: calc.pow\n#let r = pow(2, 3)"), Value::Int(8));
        assert_eq!(
            result_of("#import std: array.zip as z\n#let r = z == array.zip"),
            Value::Bool(true)
        );
        assert_eq!(
            result_of("#import std: grid.cell\n#let r = cell == grid.cell"),
            Value::Bool(true)
        );
        assert_eq!(
            result_of("#import \"m.typ\": n, n.w\n#let r = n.w + w"),
            Value::Int(4)
        );
        assert_eq!(
            first_error("#import std: calc.pi.something"),
            ("ExpectedFound(module|function|type, float)".into(), "pi".into())
        );
        assert_eq!(
            first_error("#let f(x) = x\n#let d = (f: f)\n#import \"m.typ\": v.x"),
            ("ExpectedFound(module|function|type, integer)".into(), "v".into())
        );
        assert_eq!(
            first_error("#import \"m.typ\": nope"),
            ("UnresolvedImport".into(), "nope".into())
        );
        let (main, errors) =
            errors_of("#import \"m.typ\": nope, v, n.nada", Features::empty());
        let found: Vec<_> = errors
            .iter()
            .map(|e| {
                (
                    e.described().to_string(),
                    main.text()[main.span_byte_range(e.span).unwrap()].to_string(),
                )
            })
            .collect();
        assert_eq!(
            found,
            vec![
                ("UnresolvedImport".to_string(), "nope".to_string()),
                ("UnresolvedImport".to_string(), "nada".to_string()),
            ]
        );
    }

    #[test]
    fn import_sources_rename_binds_the_source_with_items() {
        assert_eq!(
            result_of("#import \"m.typ\" as mm: v\n#let r = mm.v + v"),
            Value::Int(2)
        );
        assert_eq!(
            result_of(
                "#import enum as e: item\n#let r = e == enum and item == enum.item"
            ),
            Value::Bool(true)
        );
        let warned = |text: &str| -> Vec<String> {
            let (_, warnings) = eval_ok(text, Features::empty());
            let main = Source::new(
                FileId::from_raw(NonZeroU16::new(1).unwrap()),
                text.to_string(),
            )
            .unwrap();
            warnings
                .iter()
                .filter(|w| w.described() == "UnnecessaryImportRename")
                .map(|w| main.text()[main.span_byte_range(w.span).unwrap()].to_string())
                .collect()
        };
        assert_eq!(warned("#import \"m.typ\": v as v"), vec!["v"]);
        assert_eq!(warned("#import calc as calc"), vec!["calc"]);
        assert_eq!(warned("#import calc as c: pow as pow, abs"), vec!["pow"]);
        assert!(warned("#import \"m.typ\" as m").is_empty());
    }

    #[test]
    fn import_sources_feature_gated_items_follow_field_access() {
        let (main, errors) = errors_of("#import std: html", Features::empty());
        assert_eq!(
            crate::entities::source_result::described(&errors[0]),
            "ImportFeatureNotEnabled(html, html)"
        );
        assert_eq!(&main.text()[main.span_byte_range(errors[0].span).unwrap()], "html");
        assert_eq!(
            errors[0].described_hints(),
            vec![
                "TryEnablingFeature(html)".to_string(),
                "SeeCompilerFeatures".to_string(),
            ]
        );
        eval_ok("#import std: html", features(1));
    }

    #[test]
    fn import_sources_cycles_and_includes_use_language_messages() {
        let (_, errors) = errors_of("#import \"c.typ\"", Features::empty());
        assert!(errors.iter().any(|e| e.described() == "CyclicImport"), "{errors:?}");
        let (_, errors) = errors_of("#include \"i.typ\"", Features::empty());
        assert!(errors.iter().any(|e| e.described() == "CyclicImport"), "{errors:?}");
        assert_eq!(
            first_error("#include 1"),
            ("ExpectedFound(path|module, integer)".into(), "1".into())
        );
        let (main, errors) =
            errors_of("#import \"m.typ\" as m\n#include m", Features::empty());
        assert_eq!(
            crate::entities::source_result::described(&errors[0]),
            "CannotIncludeModule"
        );
        assert_eq!(errors[0].described_hints(), vec!["TryIncludeModuleFile".to_string()]);
        assert_eq!(&main.text()[main.span_byte_range(errors[0].span).unwrap()], "m");
    }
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
        fn include_source(
            &self,
            _: FileId,
            _: &str,
        ) -> Result<Source, crate::entities::source_result::Message> {
            panic!("refused include accessed World")
        }
        fn include_path(
            &self,
            _: &crate::entities::path::RootedPath,
        ) -> Result<Source, crate::entities::source_result::Message> {
            panic!("refused include accessed World")
        }
    }

    #[test]
    fn v16_c_invalid_include_rejects_before_world_access() {
        for (value, kind) in
            [("none", "none"), ("true", "boolean"), ("42", "integer"), ("[x]", "content")]
        {
            let text = format!("#include {value}");
            let world = TestWorld::new(&text);
            let errors =
                crate::compiler::eval::tests::eval_for_test(&world, &world.source)
                    .unwrap_err();
            assert_eq!(
                crate::entities::source_result::described(&errors[0]),
                format!("ExpectedFound(path|module, {kind})")
            );
            assert_eq!(world.source.span_byte_range(errors[0].span), Some(9..text.len()));
            assert!(errors[0].trace.is_empty());
        }
    }
}

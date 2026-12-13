//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/infra/query_helpers.md
//! @prompt-hash e151c2dc
//! @layer L3
//! @updated 2026-10-07
//!
//! Compiled CLI queries: the complete paged context is compiled once, the
//! selector is evaluated as a code expression and the located result values are
//! read from the final introspector.

use typst_core::contracts::world::World;
use typst_core::entities::content::Content;
use typst_core::entities::introspector::{Introspector, TagIntrospector};
use typst_core::entities::source::Source;
use typst_core::entities::source_result::SourceDiagnostic;
use typst_core::entities::source_result::{Message, MessageKey};
use typst_core::entities::value::Value;

/// Compilation diagnostics and retrieval failures have distinct CLI envelopes.
#[derive(Debug)]
pub enum CompiledQueryError {
    Compilation(Vec<SourceDiagnostic>),
    /// Reading the query result failed; the message is keyed (ADR-0133).
    Retrieval(Message),
    /// The selector expression failed; its diagnostics are rendered in L2 (ADR-0133).
    Selector(Vec<SourceDiagnostic>),
    /// Reading the query result failed; its diagnostics are rendered in L2 (ADR-0133).
    Evaluation(Vec<SourceDiagnostic>),
}

/// Queries the complete paged context, preserving captured language values.
pub fn query_compiled_elements(
    world: &dyn World,
    source: &Source,
    selector: &str,
) -> (Result<Vec<Value>, CompiledQueryError>, Vec<SourceDiagnostic>) {
    let (compiled, warnings) = crate::pipeline::compile_query_context(world, source);
    let introspector = match compiled {
        Ok(introspector) => introspector,
        Err(errors) => return (Err(CompiledQueryError::Compilation(errors)), warnings),
    };
    let expression = match Source::new_with_parser(
        source.id(),
        selector.to_string(),
        typst_core::compiler::parse::parse_code,
    ) {
        Ok(expression) => expression,
        Err(errors) => return (Err(CompiledQueryError::Selector(errors)), warnings),
    };
    let (evaluated, _) =
        typst_core::compiler::eval::eval_source_with_features_and_introspector(
            world,
            &expression,
            typst_core::entities::compiler_features::Features::default(),
            &TagIntrospector::empty(),
        );
    let value = match evaluated {
        Ok(value) => value,
        Err(errors) => return (Err(CompiledQueryError::Selector(errors)), warnings),
    };
    if matches!(&value, Value::Str(_) | Value::Regex(_)) {
        return (
            Err(CompiledQueryError::Retrieval(Message::plain(
                MessageKey::QueryTextNotLocatable,
            ))),
            warnings,
        );
    }
    let mut context = typst_core::compiler::eval::EvalContext::new();
    context.introspector = introspector;
    context.in_context = true;
    let args = typst_core::entities::args::Args::positional(vec![value]);
    let queried = typst_core::compiler::stdlib::native_query(
        &mut context,
        &args,
        world,
        source.id(),
    );
    let result = match queried {
        Ok(Value::Array(mut values)) => {
            let labelled = context.introspector.query_labelled();
            for value in &mut values {
                if let Value::LocatedContent(content, location) = value {
                    if content.fields().is_none()
                        && !matches!(content.content(), Content::Label(_))
                    {
                        if let Some((label, _)) =
                            labelled.iter().find(|(_, found)| found == location)
                        {
                            *content =
                                typst_core::entities::value::IntrospectedContent::new(
                                    Content::label_auto(
                                        label.0.as_str(),
                                        content.content().clone(),
                                    ),
                                    None,
                                );
                        }
                    }
                }
            }
            Ok(values)
        }
        Ok(_) => Err(CompiledQueryError::Retrieval(Message::plain(
            MessageKey::QueryResultNotArray,
        ))),
        Err(errors) => Err(CompiledQueryError::Evaluation(errors)),
    };
    (result, warnings)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::SystemWorld;
    use std::path::{Path, PathBuf};

    struct TempDir(PathBuf);

    impl TempDir {
        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn tempdir() -> TempDir {
        let path = std::env::temp_dir().join(format!(
            "typst-p206c-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.subsec_nanos())
                .unwrap_or(0)
        ));
        std::fs::create_dir_all(&path).unwrap();
        TempDir(path)
    }

    fn world_from_str(src: &str) -> (SystemWorld, TempDir) {
        let dir = tempdir();
        std::fs::write(dir.path().join("main.typ"), src).unwrap();
        let world = SystemWorld::new(dir.path(), "main.typ").unwrap();
        (world, dir)
    }

    fn run_query(src: &str, selector: &str) -> Result<Vec<Value>, CompiledQueryError> {
        let (world, _dir) = world_from_str(src);
        let source = world.source(world.main()).unwrap();
        let (result, warnings) = query_compiled_elements(&world, &source, selector);
        assert!(warnings.is_empty(), "warnings inesperados: {warnings:?}");
        result
    }

    fn located_contents(values: Vec<Value>) -> Vec<Content> {
        values
            .into_iter()
            .map(|value| match value {
                Value::LocatedContent(content, _) => content.into_content(),
                other => panic!("expected located query content, got {other:?}"),
            })
            .collect()
    }

    #[test]
    fn p206c_query_kind_heading_count() {
        let src = "= Primeiro\n\n= Segundo\n\n= Terceiro\n";
        let values = run_query(src, "heading").unwrap();
        assert_eq!(values.len(), 3);
    }

    #[test]
    fn p206c_query_kind_metadata_values() {
        let src = "#metadata(\"primeiro\")\n\n#metadata(\"segundo\")\n";
        let contents = located_contents(run_query(src, "metadata").unwrap());
        assert_eq!(contents.len(), 2);
        let texts: Vec<String> = contents
            .iter()
            .map(|content| match content {
                Content::Metadata(metadata) => match &*metadata.value {
                    Value::Str(text) => text.to_string(),
                    other => panic!("expected string metadata, got {other:?}"),
                },
                other => panic!("expected metadata, got {other:?}"),
            })
            .collect();
        assert!(texts.iter().any(|v| v == "primeiro"));
        assert!(texts.iter().any(|v| v == "segundo"));
    }

    #[test]
    fn p206c_query_kind_vazio() {
        // Source sem headings; query devolve count 0.
        let src = "Apenas texto plano.\n";
        assert!(run_query(src, "heading").unwrap().is_empty());
    }

    #[test]
    fn p206c_query_invalid_selector_propaga_erro() {
        let src = "= Heading\n";
        let err = run_query(src, "weird.where(level: 1)").unwrap_err();
        assert!(matches!(err, CompiledQueryError::Selector(_)), "got {err:?}");
    }

    #[test]
    fn p494_query_footnote_count() {
        let values = run_query("Texto#footnote[Nota]", "footnote").unwrap();
        assert_eq!(values.len(), 1);
    }

    fn p1285_query_elements(src: &str, selector: &str) -> Vec<Content> {
        located_contents(
            run_query(src, selector)
                .unwrap_or_else(|error| panic!("query falhou: {error:?}")),
        )
    }

    #[test]
    fn p1285_query_elements_recupera_metadata_e_figure_na_ordem() {
        let src = "#metadata((name: \"x\", n: 2))\n#figure[one]\n";

        let metadata = p1285_query_elements(src, "metadata");
        assert_eq!(metadata.len(), 1);
        assert!(matches!(metadata[0], Content::Metadata(_)));

        let figures = p1285_query_elements(src, "figure");
        assert_eq!(figures.len(), 1);
        assert!(matches!(figures[0], Content::Figure(_)));
    }

    #[test]
    fn p1285_query_elements_transporta_label_sem_criar_match_extra() {
        let elements = p1285_query_elements("#metadata(1) <fig-one>\n", "<fig-one>");
        assert_eq!(elements.len(), 1);
        let Content::Label(label) = &elements[0] else {
            panic!("label deve envolver o elemento original: {:?}", elements[0]);
        };
        assert_eq!(label.name.as_str(), "fig-one");
        assert!(matches!(label.body, Content::Metadata(_)));
    }

    #[test]
    fn query_elements_carry_a_figure_label_in_its_snapshot_fields() {
        let values = run_query("#figure[one] <fig-one>\n", "<fig-one>").unwrap();
        assert_eq!(values.len(), 1);
        let Value::LocatedContent(content, _) = &values[0] else {
            panic!("expected located query content, got {:?}", values[0]);
        };
        assert!(matches!(content.content(), Content::Figure(_)));
        assert_eq!(
            content.fields().and_then(|fields| fields.get("label")),
            Some(&Value::Label(typst_core::entities::label::Label("fig-one".into())))
        );
    }
}

#[cfg(test)]
mod compiled_query_tests {
    use super::*;
    use crate::world::SystemWorld;
    #[test]
    fn compiled_query_distinguishes_document_and_retrieval_and_retains_context_values() {
        let root = std::env::current_dir().unwrap();
        let world = SystemWorld::for_stdin(root.clone(), "#unknown".into());
        let source = world.source(world.main()).unwrap();
        let (result, _) = query_compiled_elements(&world, &source, "unknown_selector");
        assert!(matches!(result, Err(CompiledQueryError::Compilation(_))));
        let world =
            SystemWorld::for_stdin(root.clone(), "#context metadata(\"x\")".into());
        let source = world.source(world.main()).unwrap();
        let (result, _) = query_compiled_elements(&world, &source, "metadata");
        let values = result.unwrap();
        assert_eq!(values.len(), 1);
        assert!(matches!(&values[0], Value::LocatedContent(_, _)));
        let (result, _) = query_compiled_elements(&world, &source, "unknown_selector");
        assert!(
            matches!(&result, Err(CompiledQueryError::Selector(errors)) if errors[0].message == typst_core::entities::source_result::Message::new(
                typst_core::entities::source_result::MessageKey::UnknownVariable,
                vec![typst_core::entities::source_result::MessageArg::Name("unknown_selector".into())],
            ))
        );
        let (result, _) = query_compiled_elements(&world, &source, "\"x\"");
        assert!(
            matches!(result, Err(CompiledQueryError::Retrieval(message)) if message.key == MessageKey::QueryTextNotLocatable)
        );
    }
}

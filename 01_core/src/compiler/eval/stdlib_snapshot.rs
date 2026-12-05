//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/eval/stdlib_snapshot.md
//! @prompt-hash baf6cc19
//! @layer L1
//! @updated 2026-11-08
//!
//! Caller-owned immutable builtin library graph.

use crate::contracts::world::SysInputs;
use crate::entities::compiler_features::Features;
use crate::entities::func::Func;
use crate::entities::module::Module;
use crate::entities::scope::Scope;
use crate::entities::value::Value;
use std::cell::RefCell;
use std::sync::Arc;

pub(super) struct StdlibSnapshot {
    inputs: SysInputs,
    features: Features,
    scope: Scope,
    global: Scope,
}
impl StdlibSnapshot {
    fn new(inputs: SysInputs, features: Features, scope: Scope) -> Self {
        let mut library = scope.clone();
        for (name, value) in crate::compiler::stdlib::predefined_color_bindings() {
            library.define(name.as_str(), value);
        }
        library.define(
            "text",
            Value::Func(Func::native("text", crate::compiler::stdlib::native_text)),
        );
        let mut global = Scope::new();
        global.define("std", Value::Module(Module::stdlib(library.clone())));
        for (name, binding) in library.iter() {
            global.define(name, binding.value().clone());
        }
        Self { inputs, features, scope, global }
    }
    fn scope(&self) -> &Scope {
        &self.scope
    }
    pub(super) fn global(&self) -> Scope {
        self.global.clone()
    }
    fn matches(&self, inputs: &SysInputs, features: Features) -> bool {
        self.inputs.len() == inputs.len()
            && self.inputs.iter().eq(inputs.iter())
            && self.features == features
    }
}

/// Inputs are queried at the current file boundary, before this lookup.
/// Mismatch creates an isolated subtree without replacing its parent seed.
pub(super) fn resolve(
    slot: &RefCell<Option<Arc<StdlibSnapshot>>>,
    inputs: &SysInputs,
    features: Features,
) -> (Scope, Option<Arc<StdlibSnapshot>>) {
    if let Some(seed) = slot.borrow().as_ref().filter(|s| s.matches(inputs, features)) {
        return (seed.scope().clone(), Some(Arc::clone(seed)));
    }
    let seed = Arc::new(StdlibSnapshot::new(
        inputs.clone(),
        features,
        super::make_stdlib_with_features(inputs, features),
    ));
    if slot.borrow().is_none() {
        *slot.borrow_mut() = Some(Arc::clone(&seed));
    }
    (seed.scope().clone(), Some(seed))
}

pub(super) fn root_resolve(
    slot: &RefCell<Option<Arc<StdlibSnapshot>>>,
    inputs: &SysInputs,
    features: Features,
) -> Arc<StdlibSnapshot> {
    root_graph_with(slot, inputs, features, || {
        super::make_stdlib_with_features(inputs, features)
    })
}
fn root_graph_with(
    slot: &RefCell<Option<Arc<StdlibSnapshot>>>,
    inputs: &SysInputs,
    features: Features,
    build: impl FnOnce() -> Scope,
) -> Arc<StdlibSnapshot> {
    let bytes = inputs.iter().try_fold(0usize, |size, (key, value)| {
        size.checked_add(key.len())?.checked_add(value.len())
    });
    if inputs.len() > 256 || bytes.is_none_or(|size| size > 131072) {
        *slot.borrow_mut() = None;
        return Arc::new(StdlibSnapshot::new(inputs.clone(), features, build()));
    }
    if let Some(seed) = slot.borrow().as_ref().filter(|s| s.matches(inputs, features)) {
        return Arc::clone(seed);
    }
    let seed = Arc::new(StdlibSnapshot::new(inputs.clone(), features, build()));
    *slot.borrow_mut() = Some(Arc::clone(&seed));
    seed
}
#[cfg(test)]
fn root_with(
    slot: &RefCell<Option<Arc<StdlibSnapshot>>>,
    inputs: &SysInputs,
    features: Features,
    build: impl FnOnce() -> Scope,
) -> Scope {
    root_graph_with(slot, inputs, features, build).scope().clone()
}

mod tests;
#[cfg(test)]
mod context_creation_tests {
    #[test]
    fn fresh_eval_context_keeps_stdlib_snapshot_unallocated_until_composition() {
        let context = super::super::EvalContext::new();
        assert!(context.stdlib_snapshot.borrow().is_none());
    }
}

#[cfg(test)]
mod script_evaluation_parity_tests {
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

    fn holds(expression: &str) {
        let (result, _) =
            crate::compiler::eval::eval_expression(&TestWorld::default(), expression);
        assert_eq!(
            result.unwrap_or_else(|errors| panic!("{expression}: {errors:?}")),
            Value::Bool(true),
            "{expression}"
        );
    }

    #[test]
    fn script_evaluation_std_contains_text_and_colors() {
        holds(
            r#"{ let text = "bar"; type(std.text) == function and type(std.red) == color }"#,
        );
        holds(r#""text" in dictionary(std)"#);
    }
}

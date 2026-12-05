//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/eval/bindings/mod.md
//! @prompt-hash 63847d80
//! @layer L1
//! @updated 2026-08-12
//!
//! Bindings do eval: `#let`, desestruturação, acesso a lugares mutáveis,
//! despacho de métodos, métodos de instância sobre valores e acesso a campo.
//! Extraído de `eval.rs` no Passo 96.1 conforme ADR-0037 (coesão por domínio).
//! Assinaturas simplificadas no Passo 109 (ADR-0044) via `Engine<'_>`.
//!
//! Passo 1013: fatiado em hub + 5 nós conforme ADR-0109. Ao contrário de
//! `operators/mod.rs`, este hub NÃO tem tabela de despacho: `bindings.rs`
//! era um agregado plano, sem ponto de entrada único. O hub é a fronteira
//! de re-exportação que mantém `bindings::<fn>` válido em `eval/mod.rs`.

mod access;
mod binding;
mod field_access;
mod method_dispatch;
mod value_methods;

pub(super) use access::unknown_variable;
pub(super) use binding::{
    destructure_let, eval_assign, eval_destruct_assignment, eval_let,
};
#[cfg(test)]
pub(crate) use field_access::eval_content_method_at;
pub(super) use field_access::{
    check_module_field_feature, eval_field_access, eval_field_access_with_target,
    eval_value_field_access, field_callee_error, get_rule_callee_error,
    module_field_gate, value_scope, warn_deprecated_symbol_binding, NoScope,
};
pub(crate) use field_access::{
    eval_content_method, eval_introspected_content_method_at,
    eval_outline_entry_body_method, native_sequence, native_symbol_element,
};
pub(crate) use method_dispatch::call_mutating_method_on_copy;
pub(super) use method_dispatch::{
    is_mutating_method, try_eval_mutating_method, MutatingCall,
};
pub(super) use value_methods::{
    eval_color_method, eval_counter_method_value, eval_counter_static_method_value,
    eval_selector_before_after, eval_selector_or_and, eval_selector_within,
    eval_state_method, eval_version_method_value, value_to_query_selector,
};
pub(crate) use value_methods::{
    eval_element_where, native_element_fields, native_function_where,
    resolve_state_label, validate_element_locatability,
};

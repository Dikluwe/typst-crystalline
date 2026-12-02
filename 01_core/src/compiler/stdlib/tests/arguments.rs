//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/tests/arguments.md
//! @prompt-hash 618b82e8
//! @layer L1
//! @updated 2026-09-26

use super::*;

#[test]
fn expect_no_named_retorna_err_com_named_arg() {
    let mut a = p(vec![]);
    a.named.insert("foo".into(), Value::Int(1));
    let result: SourceResult<()> = expect_no_named(&a.named);
    assert!(result.is_err());
    let diagnostic = &result.unwrap_err()[0];
    let keyed = diagnostic.keyed.as_ref().expect("keyed diagnostic");
    assert_eq!(keyed.key, MessageKey::UnexpectedNamedArgument);
    assert_eq!(keyed.args, vec![MessageArg::Name("foo".into())]);
}

#[test]
fn expect_no_named_ok_com_vazio() {
    let a = p(vec![]);
    assert!(expect_no_named(&a.named).is_ok());
}

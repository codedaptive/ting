// codechi:test zut
use super::test_support::*;
use ::shared::Language;
use ::shared::NodeKind;

#[test]
fn the_approved_native_grammar_parses_the_module_and_records_without_kernel_fallback() {
    let result = run("-module(m). -record(r, {x}). f() -> #r{x = ok}.");
    assert!(result.errors.is_empty());
    assert!(result.nodes.iter().all(|n| n.language == Language::Erlang));
    assert_eq!(named(&result, "r").kind, NodeKind::Struct);
    assert_eq!(named(&result, "f").qualified_name, "m::f/0");
}
